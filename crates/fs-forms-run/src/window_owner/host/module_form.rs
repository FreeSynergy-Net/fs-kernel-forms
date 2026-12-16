//! A module form in a window of its own (`open_module_form` of the real owner): the records of the module come from the same port and
//! hub as those of a frontend (its OWN held connection, which signs off when the window is gone), the page is the generic page of the
//! form (`module_form`), drawn by the existing `empty-state` block: title, the rows as its line, the refusal, and the buttons Confirm and
//! Cancel. Closing the window without a confirm tells the observer `Cancelled`; the fields of an editable form are not drawn yet (the
//! open is refused with its own code, never a window that cannot be filled in).
//!
//! Pattern: Adapter (the session of the form in, a screen of `fs-components-app` out) over the same ports as the frontends.

use std::collections::HashMap;
use std::sync::{Arc, Mutex, PoisonError};

use fs_components_app::{AppWidget, Element, Screen, Surface};
use fs_components_widgets::states::{self, EmptyState};

use super::HostWindows;
use crate::module_form::Entered;
use crate::module_form::{ModuleFormSession, ModuleForms};
use crate::open_module_form::{ModuleFormOpened, OpenModuleForm};
use crate::record_hub::{RecordGrip, RecordKey};
use crate::repaint::Repaint;
use crate::view::Coded;
use crate::window_owner::WindowId;
use crate::words::words;

/// The id of the one screen of a module form window.
const SCREEN: &str = "module-form";

/// The window of a form, once it exists (the buttons and `close` quit it).
pub(super) type Cell = Arc<Mutex<Option<AppWidget>>>;

/// The windows of the open forms, by id.
pub(super) type Cells = Arc<Mutex<HashMap<WindowId, Cell>>>;

/// What the screen draws and what its buttons do.
struct FormSurface {
    session: Arc<ModuleFormSession>,
    forms: Arc<ModuleForms>,
    texts: fs_components_mf2::Mf2Texts,
    locale: fs_components_words::Locale,
    window: Cell,
    repaint: Arc<dyn Repaint>,
    /// Holds the connection of this window to its module while the window stands.
    _grip: RecordGrip,
}

impl FormSurface {
    pub(super) fn quit(window: &Cell) {
        let app = window.lock().unwrap_or_else(PoisonError::into_inner).take();
        if let Some(app) = app {
            app.quit();
        }
    }
}

impl Surface for FormSurface {
    fn build(&self, _width: f32, _height: f32) -> Box<dyn Element> {
        let page = self.session.page();
        let lines = self.session.lines(&self.texts, &self.locale);
        let mut state =
            EmptyState::new(&self.session.title_text(&self.texts, &self.locale)).id("module-form");
        if !lines.is_empty() {
            state = state.text(&lines.join("\n"));
        }
        let (id, forms, window, repaint) = (
            self.session.id().clone(),
            Arc::clone(&self.forms),
            Arc::clone(&self.window),
            Arc::clone(&self.repaint),
        );
        // like the dialog of `create_ask`, the confirm runs `gate.fire` in the click itself (no longer block of the UI than that one)
        let confirm = move || confirm_in(&forms, &id, &window, &*repaint);
        let window = Arc::clone(&self.window);
        let [yes, no] = page.buttons().map(|b| self.texts.plain(b.word()));
        Box::new(
            state
                .named_action("confirm", &yes, None, confirm)
                .named_action("cancel", &no, None, move || Self::quit(&window))
                .build(),
        )
    }

    fn styles(&self) -> String {
        states::STYLES.to_owned()
    }
}

/// The person pressed Confirm: accepted, the window goes; refused, the page shows the code (the window is woken to draw it).
fn confirm_in(forms: &ModuleForms, id: &WindowId, window: &Cell, repaint: &dyn Repaint) {
    match forms.confirm(id) {
        Ok(()) => FormSurface::quit(window),
        Err(_) => repaint.wake(),
    }
}

impl HostWindows {
    /// The session of an open module form window: its page, to read what the person sees.
    ///
    /// Test seam: only with the cargo feature `testing`, which no shipped build enables.
    #[cfg(feature = "testing")]
    #[must_use]
    pub fn module_form(&self, id: &WindowId) -> Option<Arc<ModuleFormSession>> {
        self.forms.get(id)
    }

    /// The person presses Confirm in `id`; the same path as the button.
    ///
    /// Test seam: only with the cargo feature `testing`, which no shipped build enables (no code may confirm for the person).
    #[cfg(feature = "testing")]
    pub fn press_confirm(&self, id: &WindowId) {
        let cell = self
            .form_cells
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .get(id)
            .cloned();
        if let Some(cell) = cell {
            confirm_in(&self.forms, id, &cell, &*self.core.repaint);
        }
    }

    /// The module form window of `req` (see the module).
    pub(super) fn open_form(&self, req: &OpenModuleForm) -> Result<ModuleFormOpened, Coded> {
        let module = self.core.modules.provider(&req.provider)?;
        let key = RecordKey {
            range: req.provider.to_string(),
            scope: None,
        };
        let grip = self.core.hub.attach(&key, &module)?;
        let session = match self.forms.enter(grip.records(), req)? {
            Entered::New(session) => session,
            // open already: one window; the observer of this request hears its end
            Entered::Waiting(first) => return Ok(ModuleForms::handle(&first)),
        };
        let id = session.id().clone();
        if let Some(undrawable) = session.undrawable() {
            self.forms.drop_failed(&id);
            return Err(undrawable);
        }
        self.show_form(&session, grip)
            .inspect_err(|_| self.forms.drop_failed(&id))?;
        Ok(ModuleForms::handle(&session))
    }

    fn show_form(&self, session: &Arc<ModuleFormSession>, grip: RecordGrip) -> Result<(), Coded> {
        let id: WindowId = session.id().clone();
        let texts = words(&self.core.locale);
        let window: Cell = Arc::default();
        let surface = FormSurface {
            session: Arc::clone(session),
            forms: Arc::clone(&self.forms),
            texts: words(&self.core.locale),
            locale: self.core.locale.clone(),
            window: Arc::clone(&window),
            repaint: Arc::clone(&self.core.repaint),
            _grip: grip,
        };
        let failed = |_: fs_components_app::AppError| {
            Coded::new("host-notice-window-failed").with("id", id.as_str())
        };
        let head = session.title_text(&texts, &self.core.locale);
        let screen = Screen::new(SCREEN, SCREEN, Arc::new(surface));
        let app = AppWidget::new(head, vec![screen]).map_err(failed)?;
        *window.lock().unwrap_or_else(PoisonError::into_inner) = Some(app.clone());
        let (forms, cells) = (Arc::clone(&self.forms), Arc::clone(&self.form_cells));
        cells
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .insert(id.clone(), window);
        let shown = self.surfaces.show(
            app,
            Box::new(move || {
                // the window is gone (the person closed it, or Cancel): not confirmed = Cancelled; the grip falls with the surface
                forms.close(&id);
                cells
                    .lock()
                    .unwrap_or_else(PoisonError::into_inner)
                    .remove(&id);
            }),
        );
        if shown.is_err() {
            self.form_cells
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .remove(session.id());
        }
        shown
    }

    /// Closes the module form window `id`: the observer hears `Cancelled` unless it was answered, then the window goes. `false` = no such form.
    pub(super) fn close_form(&self, id: &WindowId) -> bool {
        let cell = self
            .form_cells
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .remove(id);
        let was_open = self.forms.close(id);
        if let Some(cell) = cell {
            FormSurface::quit(&cell);
        }
        was_open
    }
}
