//! The ONE window of a run that has a first act (FA-1): the host widget that `launch` shows. Its surface draws the form of the module
//! while the [`Sequence`] is at [`Step::First`] and, once it is at [`Step::Program`], the whole program widget in its place (a content
//! swap inside the one launch window: first, styled, with keys and scrolling). The program keeps its own chrome, so the host shell
//! draws none then (no bar, no status line). The styles of both are joined once; the quit of the program closes the host window.
//!
//! Known limit: the title stays the one of the form (the components have no `set_title`).
//!
//! Pattern: State (the sequence decides which content) behind one Surface; Command objects ([`Switch`]) for the two buttons.

use std::sync::Arc;

use fs_components::blinc::layout::div::{Div, div};
use fs_components_app::{AppError, AppWidget, Element, Screen, Surface};
use fs_components_mf2::Mf2Texts;
use fs_components_widgets::states::{self, EmptyState};

use crate::first_act::{FirstAct, Sequence, Step};
use crate::repaint::{BlincRepaint, Repaint};

const SCREEN: &str = "first-act";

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

struct HostSurface {
    switch: Arc<Switch>,
    program: AppWidget,
    texts: Mf2Texts,
    styles: String,
}

impl HostSurface {
    fn form(&self) -> Box<dyn Element> {
        let Some(session) = self.switch.seq.session() else {
            return Box::new(div());
        };
        let page = session.page();
        let lines: Vec<String> = page
            .rows
            .iter()
            .map(|r| format!("{}: {}", self.texts.plain(&r.label), r.value))
            .chain(page.notice.iter().map(|c| self.texts.plain(&c.code)))
            .collect();
        let mut state = EmptyState::new(&self.texts.plain(&page.title)).id("module-form");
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

    fn on_program(&self) -> bool {
        self.switch.seq.step() == Step::Program
    }
}

impl Surface for HostSurface {
    fn build(&self, width: f32, height: f32) -> Box<dyn Element> {
        if self.on_program() {
            Box::new(self.program.build(width, height))
        } else {
            self.form()
        }
    }

    fn styles(&self) -> String {
        self.styles.clone()
    }

    /// The program draws its own title bar and menus, so the host shell leaves its bar out (height 0) once the program shows.
    fn bar(&self, _menus: Option<Div>, _width: f32) -> Option<(Div, f32)> {
        self.on_program().then(|| (div(), 0.0))
    }

    fn status_line(&self) -> bool {
        !self.on_program()
    }
}

/// The host window of a run with a first act.
pub struct FirstWindow {
    widget: AppWidget,
    switch: Arc<Switch>,
}

impl FirstWindow {
    /// The host widget over `program`, drawing the form of `seq` first. The quit of `program` closes the host window.
    ///
    /// # Errors
    /// The shell could not be made.
    pub fn new(
        seq: Arc<Sequence>,
        program: &AppWidget,
        texts: Mf2Texts,
        repaint: Arc<dyn Repaint>,
    ) -> Result<Self, AppError> {
        let title = seq
            .session()
            .map(|s| texts.plain(&s.page().title))
            .unwrap_or_default();
        let switch = Arc::new(Switch { seq, repaint });
        // the shell sheets come from the host; of the program's sheet only what follows them is added
        let blank =
            AppWidget::new("", vec![Screen::new(SCREEN, SCREEN, Arc::new(Nothing))])?.styles();
        let all = program.styles();
        let own = all.strip_prefix(&blank).unwrap_or(&all);
        let styles = if own.contains(states::STYLES) {
            own.to_owned()
        } else {
            format!("{own}{}", states::STYLES)
        };
        let surface = HostSurface {
            switch: Arc::clone(&switch),
            program: program.clone(),
            texts,
            styles,
        };
        let widget = AppWidget::new(title, vec![Screen::new(SCREEN, SCREEN, Arc::new(surface))])?;
        let host = widget.clone();
        program.set_quit(move || {
            host.quit();
        });
        Ok(Self { widget, switch })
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

/// A surface with nothing in it (to read the style sheet of the bare shell).
struct Nothing;

impl Surface for Nothing {
    fn build(&self, _: f32, _: f32) -> Box<dyn Element> {
        Box::new(div())
    }
}

/// The widget `launch` shows and the sequence to settle after it ends: the host window when there is a first act that started and
/// the run is a real window (a picture run shows the program only); else the program widget as it is.
pub(crate) fn host(
    first: Option<FirstAct>,
    real: bool,
    program: AppWidget,
    texts: Mf2Texts,
) -> (AppWidget, Option<Arc<Sequence>>) {
    let Some(first) = first.filter(|_| real) else {
        return (program, None);
    };
    let seq = Arc::new(first.begin());
    if seq.step() == Step::Program {
        return (program, None); // the form could not start; the observer heard `Refused`
    }
    match FirstWindow::new(Arc::clone(&seq), &program, texts, Arc::new(BlincRepaint)) {
        Ok(window) => (window.widget, Some(seq)),
        Err(e) => {
            eprintln!("fs-forms-run: {e}");
            seq.window_closed();
            (program, None)
        }
    }
}

/// The launch window ended: a form still shown ends as `Cancelled` (the person closed the only window; nothing reopens).
pub(crate) fn settle(seq: Option<&Sequence>) {
    if let Some(seq) = seq {
        seq.window_closed();
    }
}
