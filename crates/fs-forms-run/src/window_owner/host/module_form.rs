//! A module form in a window of its own (`open_module_form` of the real owner): the records of the module come from the same port and
//! hub as those of a frontend (its OWN held connection, which signs off when the window is gone), the page is the generic page of the
//! form (`module_form`), drawn by its body (`form_body`: two buttons, or the dialog of the create command with its fields). Closing
//! the window without a confirm tells the observer `Cancelled`; a record form is not drawn yet (the open is refused with its own
//! code, never a window that cannot be filled in).
//!
//! Pattern: Adapter (the session of the form in, a screen of `fs-components-app` out) over the same ports as the frontends.

use std::collections::HashMap;
use std::sync::{Arc, Mutex, PoisonError};

use fs_components_app::{AppWidget, Element, Screen, Surface};

use super::HostWindows;
use crate::form_body::{self, BodyParts, FormBody, Hooks, body_of};
use crate::module_form::Entered;
use crate::module_form::{ModuleFormSession, ModuleForms};
use crate::open_module_form::{ModuleFormOpened, OpenModuleForm};
use crate::record_hub::{RecordGrip, RecordKey};
use crate::view::Coded;
use crate::window_owner::WindowId;
use crate::words::words;

/// The id of the one screen of a module form window.
const SCREEN: &str = "module-form";

/// The window of a form, once it exists (the buttons and `close` quit it).
type Cell = Arc<Mutex<Option<AppWidget>>>;

/// An open form window: the window and what it draws.
pub(super) struct FormWindow {
    window: Cell,
    #[cfg_attr(not(feature = "testing"), allow(dead_code))]
    body: Arc<dyn FormBody>,
}

/// The windows of the open forms, by id.
pub(super) type Cells = Arc<Mutex<HashMap<WindowId, FormWindow>>>;

/// What the screen draws: the body of the form.
struct FormSurface {
    body: Arc<dyn FormBody>,
    /// Holds the connection of this window to its module while the window stands.
    _grip: RecordGrip,
}

impl Surface for FormSurface {
    fn build(&self, _width: f32, height: f32) -> Box<dyn Element> {
        self.body.build(height)
    }

    fn styles(&self) -> String {
        form_body::styles()
    }
}

/// The window leaves its cell. The widget holds the surface, the surface the body and the body this cell: taking it out breaks
/// that circle, else the connection of the window to its module stays open.
fn take(window: &Cell) -> Option<AppWidget> {
    window.lock().unwrap_or_else(PoisonError::into_inner).take()
}

fn quit(window: &Cell) {
    if let Some(app) = take(window) {
        app.quit();
    }
}

/// The window of `id` is gone: it leaves the table and its widget falls.
fn forget_window(cells: &Cells, id: &WindowId) {
    let gone = cells
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .remove(id);
    // dropped outside the lock of the table
    if let Some(open) = gone {
        drop(take(&open.window));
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
        let body = self
            .form_cells
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .get(id)
            .map(|open| Arc::clone(&open.body));
        if let Some(body) = body {
            body.press_confirm();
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
        let body = body_of(BodyParts {
            session: Arc::clone(session),
            locale: self.core.locale.clone(),
            texts: Arc::new(words(&self.core.locale)),
            hooks: self.hooks(session, &window),
        });
        let surface = FormSurface {
            body: Arc::clone(&body),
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
            .insert(id.clone(), FormWindow { window, body });
        let shown = self.surfaces.show(
            app,
            Box::new(move || {
                // the window is gone (the person closed it, or Cancel): not confirmed = Cancelled; the grip falls with the surface
                forms.close(&id);
                forget_window(&cells, &id);
            }),
        );
        if shown.is_err() {
            forget_window(&self.form_cells, session.id());
        }
        shown
    }

    /// What the body of `session` tells its window. An answered session leaves the table before the window goes; one that was
    /// not answered leaves with the window (`Cancelled`).
    fn hooks(&self, session: &Arc<ModuleFormSession>, window: &Cell) -> Hooks {
        let (forms, session, window) = (
            Arc::clone(&self.forms),
            Arc::clone(session),
            Arc::clone(window),
        );
        let repaint = Arc::clone(&self.core.repaint);
        Hooks {
            done: Arc::new(move || {
                if session.ended() {
                    forms.forget(session.id());
                }
                quit(&window);
            }),
            wake: Arc::new(move || repaint.wake()),
        }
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
            quit(&cell.window);
        }
        was_open
    }
}
