//! The way a window asks its host to show the same program in another frontend (the line "other frontend" of the program menu). A
//! window made from files cannot change its frontend; the process around it can (the starter opens `--frontend ID`). This file is the
//! contract only: the starter implements [`OpenWith`] later, `fs-forms` knows no starter (ADR 0105, no edge to it). Without a host
//! that does ([`NoOpenWith`], the default of [`crate::Sources::open_with`]) the lines stay locked "not finished yet".
//!
//! Pattern: Command port + Null Object – the click is one command to the host of the process, and a host that has none answers with a
//! refusal the window can say, so the window never asks whether there is one.

use std::fmt;
use std::sync::Arc;

use fs_components_app::{AppWidget, Status};
use fs_components_mf2::Mf2Texts;

use crate::view::Coded;

/// The code of a host that cannot switch the frontend of a window (the Null Object says it).
pub const SWITCH_UNAVAILABLE: &str = "host-notice-frontend-switch-unavailable";
/// The code of a frontend no description of the program carries (its text exists since the owner of the open frontends).
pub const FRONTEND_UNKNOWN: &str = "host-notice-frontend-unknown";
/// The code of a program the host of this process does not run (the host opens a frontend of the program of its own window only).
pub const PROGRAM_OTHER: &str = "host-notice-program-other";
/// The code of a switch that was tried and did not work; the old window stays.
pub const SWITCH_FAILED: &str = "host-notice-switch-failed";

/// The id of a line "other frontend" of the program menu is this prefix and the frontend id.
pub(crate) const LINE_PREFIX: &str = "other-view-";

fn checked(text: &str) -> Option<String> {
    let ok = !text.is_empty() && !text.chars().any(|c| c.is_whitespace() || c.is_control());
    ok.then(|| text.to_owned())
}

/// Pattern: Value Object – the `AppStream` id of a program (`net.freesynergy.Calendars`), never empty and never with a blank.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct ProgramRef(String);

impl ProgramRef {
    /// Reads the id at the edge.
    ///
    /// # Errors
    /// [`PROGRAM_OTHER`] when the text is empty or holds a blank: it names no program.
    pub fn parse(text: &str) -> Result<Self, Coded> {
        checked(text)
            .map(Self)
            .ok_or_else(|| Coded::new(PROGRAM_OTHER).with("program", text))
    }

    /// The id as text.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for ProgramRef {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// Pattern: Value Object – the id of a frontend of a program (the `--frontend ID` of the starter), never empty and never with a blank.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct FrontendRef(String);

impl FrontendRef {
    /// Reads the id at the edge.
    ///
    /// # Errors
    /// [`FRONTEND_UNKNOWN`] when the text is empty or holds a blank: it names no frontend.
    pub fn parse(text: &str) -> Result<Self, Coded> {
        checked(text)
            .map(Self)
            .ok_or_else(|| Coded::new(FRONTEND_UNKNOWN).with("id", text))
    }

    /// The id as text.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for FrontendRef {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// Pattern: Command port – asks the host of the process to open `program` with `frontend` in place of this window; the old window
/// stays if it fails. The refusal is a code the window shows as its notice: [`FRONTEND_UNKNOWN`], [`PROGRAM_OTHER`],
/// [`SWITCH_FAILED`] or [`SWITCH_UNAVAILABLE`].
pub trait OpenWith: Send + Sync {
    /// Opens `program` with `frontend` in place of this window.
    ///
    /// # Errors
    /// The code that says why nothing was switched; the window stays as it is.
    fn open_with(&self, program: &ProgramRef, frontend: &FrontendRef) -> Result<(), Coded>;

    /// Whether this host can switch at all. Default `true`; only the Null Object says `false`, and then the lines stay locked.
    fn available(&self) -> bool {
        true
    }
}

/// Pattern: Null Object – the host that cannot switch: it refuses with [`SWITCH_UNAVAILABLE`] and the lines stay locked.
#[derive(Clone, Copy, Debug, Default)]
pub struct NoOpenWith;

impl OpenWith for NoOpenWith {
    fn open_with(&self, _: &ProgramRef, _: &FrontendRef) -> Result<(), Coded> {
        Err(Coded::new(SWITCH_UNAVAILABLE))
    }

    fn available(&self) -> bool {
        false
    }
}

/// Pattern: Command – the lines "other frontend" of one window: the program the window is for and the port that switches. Outside
/// code tells it the id of a clicked line and gets what happened.
pub(crate) struct Switch {
    port: Arc<dyn OpenWith>,
    program: ProgramRef,
}

impl Switch {
    /// The switch of a window for `program`; `None` when the port cannot switch or the program has no usable id (the lines stay locked).
    pub(crate) fn of(port: Arc<dyn OpenWith>, program: &str) -> Option<Arc<Self>> {
        let program = ProgramRef::parse(program).ok()?;
        port.available().then(|| Arc::new(Self { port, program }))
    }

    /// A click on the menu line `line`: `None` when it is no line "other frontend", else what the port answered.
    pub(crate) fn click(&self, line: &str) -> Option<Result<(), Coded>> {
        let id = line.strip_prefix(LINE_PREFIX)?;
        Some(
            FrontendRef::parse(id)
                .and_then(|frontend| self.port.open_with(&self.program, &frontend)),
        )
    }
}

impl Switch {
    /// Answers a click on the menu line `line`: `false` when it is no line "other frontend"; else the port is told and a refusal goes
    /// to the status line of `app` (the old window stays as it is).
    pub(crate) fn run(&self, line: &str, (app, texts): (&AppWidget, &Mf2Texts)) -> bool {
        let Some(done) = self.click(line) else {
            return false;
        };
        if let Err(why) = done {
            app.set_status(Some(Status::Problem(crate::parts::line(texts, &why))));
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Mutex;

    use super::*;

    #[derive(Default)]
    struct Spy {
        calls: Mutex<Vec<(String, String)>>,
        refuse: Option<&'static str>,
    }

    impl OpenWith for Spy {
        fn open_with(&self, p: &ProgramRef, f: &FrontendRef) -> Result<(), Coded> {
            self.calls
                .lock()
                .expect("lock")
                .push((p.to_string(), f.to_string()));
            self.refuse.map_or(Ok(()), |c| Err(Coded::new(c)))
        }
    }

    #[test]
    fn a_click_calls_the_port_once_with_the_program_and_the_frontend() {
        let spy = Arc::new(Spy::default());
        let switch = Switch::of(spy.clone(), "net.freesynergy.Calendars").expect("real port");
        assert_eq!(switch.click("other-view-dispatch"), Some(Ok(())));
        let calls = spy.calls.lock().expect("lock").clone();
        assert_eq!(
            calls,
            [("net.freesynergy.Calendars".into(), "dispatch".into())]
        );
        assert_eq!(switch.click("app.settings"), None, "no such line");
        assert_eq!(spy.calls.lock().expect("lock").len(), 1);
    }

    #[test]
    fn a_refusal_comes_back_as_its_code() {
        let spy = Arc::new(Spy {
            refuse: Some(SWITCH_FAILED),
            ..Spy::default()
        });
        let switch = Switch::of(spy, "net.freesynergy.Calendars").expect("real port");
        let said = switch.click("other-view-dispatch").expect("a line");
        assert_eq!(said.expect_err("refused").code, SWITCH_FAILED);
    }

    #[test]
    fn a_port_that_can_switch_but_an_unparsable_program_gives_no_switch() {
        assert!(Switch::of(Arc::new(Spy::default()), "").is_none());
        assert!(Switch::of(Arc::new(Spy::default()), "a b").is_none());
    }

    #[test]
    fn the_null_object_makes_no_switch_and_refuses() {
        assert!(Switch::of(Arc::new(NoOpenWith), "net.freesynergy.Calendars").is_none());
        let (p, f) = (
            ProgramRef::parse("a.B").expect("p"),
            FrontendRef::parse("x").expect("f"),
        );
        assert_eq!(
            NoOpenWith.open_with(&p, &f).expect_err("refuses").code,
            SWITCH_UNAVAILABLE
        );
    }

    #[test]
    fn an_empty_or_blank_id_is_refused_at_the_edge() {
        assert_eq!(
            FrontendRef::parse("").expect_err("empty").code,
            FRONTEND_UNKNOWN
        );
        assert_eq!(
            FrontendRef::parse("a b").expect_err("blank").code,
            FRONTEND_UNKNOWN
        );
        assert_eq!(
            ProgramRef::parse(" ").expect_err("blank").code,
            PROGRAM_OTHER
        );
    }
}

#[cfg(test)]
mod window_tests;
