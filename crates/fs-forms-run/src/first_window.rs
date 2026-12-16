//! The ONE window of a run that has a first act (FA-1): the host widget that `launch` shows. Its surface draws the form of the module
//! while the [`Sequence`] is at [`Step::First`] and, once it is at [`Step::Program`], the program widget in its place (a content
//! swap inside the one launch window: first, styled, with keys and scrolling).
//!
//! The program is LAZY: it is made by a [`ProgramMaker`] inside the surface build at the moment the step becomes `Program`, once, on
//! the UI thread, never before. The code that reads late is the maker: [`crate::first_run`] runs `program_build::build`, which fetches
//! the description and opens the records then, after the host started the modules for the person who confirmed; nothing of the
//! program is captured at the construction of the window. A maker that fails ends the run with its exit code (the window is closed).
//!
//! The title is the text of the serving module for the create command (`ModuleFormSession::title_text`), else the shared "Set up"; the
//! page is the body of the form (`form_body`).
//!
//! Pattern: Lazy Initialization (the maker, once) with State (the sequence decides the content); Strategy (`form_body`) for the page of the form.

use std::sync::{Arc, Mutex, OnceLock, PoisonError};

use fs_components::blinc::layout::div::{Div, div};
use fs_components_app::{AppError, AppWidget, Element, Screen, Surface};
use fs_components_mf2::Mf2Texts;

use crate::first_act::{Sequence, Step};
use crate::first_window_style::{form_only, joined, restyle};
use crate::form_body::{BodyParts, FormBody, Hooks, body_of};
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

/// What the body tells the window: done = the form window is gone and the program follows; a refusal only draws again.
struct Switch {
    seq: Arc<Sequence>,
    /// The body of the form, `None` when the form did not start.
    body: Option<Arc<dyn FormBody>>,
    hooks: Hooks,
}

impl Switch {
    fn new(seq: Arc<Sequence>, texts: Mf2Texts, repaint: Arc<dyn Repaint>) -> Self {
        let (done_seq, done_paint, wake_paint) = (Arc::clone(&seq), Arc::clone(&repaint), repaint);
        let hooks = Hooks {
            done: Arc::new(move || {
                done_seq.window_closed();
                done_paint.wake();
            }),
            wake: Arc::new(move || wake_paint.wake()),
        };
        let body = seq.session().map(|session| {
            body_of(BodyParts {
                session: Arc::clone(session),
                locale: session_locale(),
                texts: Arc::new(texts),
                hooks: hooks.clone(),
            })
        });
        Self { seq, body, hooks }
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
    shared: Arc<Shared>,
}

impl HostSurface {
    fn form(&self, height: f32) -> Box<dyn Element> {
        self.switch
            .body
            .as_ref()
            .map_or_else(|| Box::new(div()) as Box<dyn Element>, |b| b.build(height))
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
            return self.form(height);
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
            .map(|s| s.title_text(&texts, &session_locale()))
            .unwrap_or_default();
        let switch = Arc::new(Switch::new(seq, texts, repaint));
        let shared = Arc::new(Shared::default());
        *lock(&shared.sheet) = form_only();
        let surface = HostSurface {
            switch: Arc::clone(&switch),
            maker,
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
        if let Some(body) = &self.switch.body {
            body.press_confirm();
        }
    }

    /// The person pressed Cancel ("Not now"). Test seam like [`FirstWindow::press_confirm`].
    #[cfg(feature = "testing")]
    pub fn press_cancel(&self) {
        (self.switch.hooks.done)();
    }
}
