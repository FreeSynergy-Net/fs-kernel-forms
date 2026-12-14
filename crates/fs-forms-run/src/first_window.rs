//! The ONE window of a run that has a first act (FA-1): the host widget that `launch` shows. Its surface draws the form of the module
//! while the [`Sequence`] is at [`Step::First`] and, once it is at [`Step::Program`], the program widget in its place (a content
//! swap inside the one launch window: first, styled, with keys and scrolling).
//!
//! The program is LAZY: it is made by a [`ProgramMaker`] inside the surface build at the moment the step becomes `Program`, once, on
//! the UI thread, never before. The code that reads late is the maker: [`crate::first_run`] runs `program_build::build`, which fetches
//! the description and opens the records then, after the host started the modules for the person who confirmed; nothing of the
//! program is captured at the construction of the window. A maker that fails ends the run with its exit code (the window is closed).
//!
//! Known limits: the title stays the one of the form (no `set_title` in the components); the confirm runs in the click itself (the
//! UI waits for the write, as in `create_ask`).
//!
//! Pattern: Lazy Initialization (the maker, once) with State (the sequence decides the content); Command objects ([`Switch`]) for the buttons.

use std::sync::{Arc, Mutex, OnceLock, PoisonError};

use fs_components::blinc::layout::div::{Div, div};
use fs_components_app::{AppError, AppWidget, Element, Screen, Surface};
use fs_components_mf2::Mf2Texts;
use fs_components_widgets::states::EmptyState;

use crate::first_act::{Sequence, Step};
use crate::first_window_style::{form_only, joined, restyle};
use crate::look_follow::LookFollow;
use crate::repaint::Repaint;
use crate::words::session_locale;

const SCREEN: &str = "first-act";

/// Pattern: Factory – makes the program widget when the form is done (never before).
pub trait ProgramMaker: Send + Sync {
    /// The program widget; the error is the exit code the run ends with.
    ///
    /// # Errors
    /// The exit code of the failure (a fatal fetch error: 3).
    fn make(&self) -> Result<AppWidget, i32>;

    /// The follower of the look settings for the host window, started after the swap (the sheet then holds the program's).
    /// Default: none.
    fn follow(&self, _host: &AppWidget) -> Option<LookFollow> {
        None
    }
}

impl<F: Fn() -> Result<AppWidget, i32> + Send + Sync> ProgramMaker for F {
    fn make(&self) -> Result<AppWidget, i32> {
        self()
    }
}

/// What the two buttons do: each tells the sequence and wakes the window.
struct Switch {
    seq: Arc<Sequence>,
    repaint: Arc<dyn Repaint>,
}

impl Switch {
    /// Accepted: the window of the form is done and the program follows; refused: the page shows the code and stays.
    fn confirm(&self) {
        if let Some(session) = self.seq.session()
            && session.confirm().is_ok()
        {
            self.seq.window_closed();
        }
        self.repaint.wake();
    }

    /// "Not now": `Cancelled`, then the program follows.
    fn cancel(&self) {
        self.seq.window_closed();
        self.repaint.wake();
    }
}

/// Shared between the window and its surface.
#[derive(Default)]
struct Shared {
    host: OnceLock<AppWidget>,
    program: Mutex<Option<AppWidget>>,
    sheet: Mutex<String>,
    failed: Mutex<Option<i32>>,
    follow: Mutex<Option<LookFollow>>,
}

fn lock<T>(m: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    m.lock().unwrap_or_else(PoisonError::into_inner)
}

struct HostSurface {
    switch: Arc<Switch>,
    maker: Arc<dyn ProgramMaker>,
    texts: Mf2Texts,
    shared: Arc<Shared>,
}

impl HostSurface {
    fn form(&self) -> Box<dyn Element> {
        let Some(session) = self.switch.seq.session() else {
            return Box::new(div());
        };
        let page = session.page();
        let locale = session_locale();
        let said = |key: &str| session.said(key, &self.texts, &locale);
        let lines: Vec<String> = page
            .rows
            .iter()
            .map(|r| format!("{}: {}", said(&r.label), r.value))
            .chain(page.notice.iter().map(|c| said(&c.code)))
            .collect();
        let mut state = EmptyState::new(&said(&page.title)).id("module-form");
        if !lines.is_empty() {
            state = state.text(&lines.join("\n"));
        }
        let (yes, no) = (Arc::clone(&self.switch), Arc::clone(&self.switch));
        let [ok, cancel] = page.buttons().map(|b| self.texts.plain(b.word()));
        Box::new(
            state
                .named_action("confirm", &ok, None, move || yes.confirm())
                .named_action("cancel", &cancel, None, move || no.cancel())
                .build(),
        )
    }

    /// The program, made on the first call after the swap. `None` when it failed: the run ends with the code, the window is closed.
    fn program(&self) -> Option<AppWidget> {
        let shared = &self.shared;
        if let Some(made) = lock(&shared.program).clone() {
            return Some(made);
        }
        let host = shared.host.get()?;
        if lock(&shared.failed).is_some() {
            return None;
        }
        match self.maker.make() {
            Ok(program) => {
                let to = host.clone();
                program.set_quit(move || {
                    to.quit();
                });
                *lock(&shared.sheet) = joined(&program);
                restyle(host);
                *lock(&shared.follow) = self.maker.follow(host);
                *lock(&shared.program) = Some(program.clone());
                Some(program)
            }
            Err(code) => {
                *lock(&shared.failed) = Some(code);
                host.quit();
                None
            }
        }
    }
}

impl Surface for HostSurface {
    fn build(&self, width: f32, height: f32) -> Box<dyn Element> {
        if self.switch.seq.step() == Step::First {
            return self.form();
        }
        match self.program() {
            Some(program) => Box::new(program.build(width, height)),
            None => Box::new(div()),
        }
    }

    fn styles(&self) -> String {
        lock(&self.shared.sheet).clone()
    }

    /// The program draws its own title bar and menus, so the host shell leaves its bar out (height 0) once the program shows.
    fn bar(&self, _menus: Option<Div>, _width: f32) -> Option<(Div, f32)> {
        (self.switch.seq.step() == Step::Program).then(|| (div(), 0.0))
    }

    fn status_line(&self) -> bool {
        self.switch.seq.step() == Step::First
    }
}

/// The host window of a run with a first act.
pub struct FirstWindow {
    widget: AppWidget,
    switch: Arc<Switch>,
    shared: Arc<Shared>,
}

impl FirstWindow {
    /// The host widget drawing the form of `seq` first; `maker` makes the program when the form is done.
    ///
    /// # Errors
    /// The shell could not be made.
    pub fn new(
        seq: Arc<Sequence>,
        maker: Arc<dyn ProgramMaker>,
        texts: Mf2Texts,
        repaint: Arc<dyn Repaint>,
    ) -> Result<Self, AppError> {
        let title = seq
            .session()
            .map(|s| texts.plain(&s.page().title))
            .unwrap_or_default();
        let switch = Arc::new(Switch { seq, repaint });
        let shared = Arc::new(Shared::default());
        *lock(&shared.sheet) = form_only();
        let surface = HostSurface {
            switch: Arc::clone(&switch),
            maker,
            texts,
            shared: Arc::clone(&shared),
        };
        let widget = AppWidget::new(title, vec![Screen::new(SCREEN, SCREEN, Arc::new(surface))])?;
        let _ = shared.host.set(widget.clone());
        Ok(Self {
            widget,
            switch,
            shared,
        })
    }

    /// The widget `launch` shows.
    #[must_use]
    pub fn widget(&self) -> &AppWidget {
        &self.widget
    }

    /// The sequence the window follows.
    #[must_use]
    pub fn sequence(&self) -> &Arc<Sequence> {
        &self.switch.seq
    }

    /// The exit code of a maker that failed (the run ends with it), `None` while all is well.
    #[must_use]
    pub fn failure(&self) -> Option<i32> {
        *lock(&self.shared.failed)
    }

    /// The person pressed Confirm. Test seam: only with the cargo feature `testing` (no code may confirm for the person).
    #[cfg(feature = "testing")]
    pub fn press_confirm(&self) {
        self.switch.confirm();
    }

    /// The person pressed Cancel ("Not now"). Test seam like [`FirstWindow::press_confirm`].
    #[cfg(feature = "testing")]
    pub fn press_cancel(&self) {
        self.switch.cancel();
    }
}
