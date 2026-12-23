//! A real window with a line "other frontend": the line is a command only when the host can switch, a refusal is the notice of the
//! window, and nothing else changes.
//!
//! Pattern: none (tests).

use std::sync::{Arc, Mutex};

use fs_components_app::{AppWidget, Status};
use fs_components_mf2::NoDates;
use fs_components_words::Locale;

use super::{FrontendRef, NoOpenWith, OpenWith, ProgramRef, SWITCH_FAILED, Switch};
use crate::records::NoRecords;
use crate::style::StyleCell;
use crate::view::{Coded, MenuState};

static NEXT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
const CALENDARS: &str = "net.freesynergy.Calendars";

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

/// The calendar window with a second frontend on disk, its lines made as `run` makes them.
fn window(port: Arc<dyn OpenWith>) -> (AppWidget, MenuState) {
    let calendar = include_str!("../../../../forms/calendar/calendar.toml");
    let dir = std::env::temp_dir().join(format!(
        "fs-forms-open-with-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
    ));
    std::fs::create_dir_all(&dir).expect("dir");
    std::fs::write(dir.join("calendar.toml"), calendar).expect("write");
    let other = calendar.replace("id = \"calendar\"", "id = \"dispatch\"");
    std::fs::write(dir.join("dispatch.toml"), other).expect("write");
    let locale = Locale::english();
    let mut view = crate::file::FileLink::new(&dir, "en")
        .load(CALENDARS, "calendar")
        .expect("calendar")
        .view;
    crate::other_views::add(&mut view, (&dir, &[]), (CALENDARS, "en"), port.available());
    std::fs::remove_dir_all(&dir).expect("clean");
    let state = view
        .menu
        .iter()
        .find(|m| m.id == "other-view-dispatch")
        .expect("the line")
        .state;
    let view = view.with_components(crate::components::Components::standard());
    let composition = crate::compose::compose(&view, &crate::blocks::Blocks::standard());
    let (app, ..) = crate::window::window_hosted(
        &crate::words::words(&locale),
        &locale,
        &view,
        &composition,
        Arc::new(NoRecords),
        Arc::new(StyleCell::default()),
        (
            Arc::new(fs_kernel_types::SystemClock),
            Arc::new(NoDates),
            None,
            Arc::default(),
            Switch::of(port, CALENDARS),
            (
                Arc::new(crate::referenced::NoReferencedActions),
                Arc::new(fs_components_form::secret::NoSecretSink),
                None,
            ),
        ),
    )
    .expect("window");
    (app, state)
}

#[test]
fn an_enabled_line_calls_the_port_once_with_the_right_ids() {
    let spy = Arc::new(Spy::default());
    let (app, state) = window(spy.clone());
    assert_eq!(state, MenuState::Enabled);
    let before = app.with_shell(|s| s.status().cloned());
    assert!(app.choose("other-view-dispatch"));
    let calls = spy.calls.lock().expect("lock").clone();
    assert_eq!(calls, [(CALENDARS.to_owned(), "dispatch".to_owned())]);
    assert_eq!(app.with_shell(|s| s.status().cloned()), before, "no notice");
}

#[test]
fn a_refusal_is_the_notice_of_the_window_and_nothing_else_changes() {
    let spy = Arc::new(Spy {
        refuse: Some(SWITCH_FAILED),
        ..Spy::default()
    });
    let (app, _) = window(spy.clone());
    assert!(app.choose("other-view-dispatch"));
    assert_eq!(spy.calls.lock().expect("lock").len(), 1);
    let said = app.with_shell(|s| s.status().cloned());
    assert!(
        matches!(&said, Some(Status::Problem(t)) if t.contains("could not be opened")),
        "{said:?}"
    );
}

#[test]
fn without_a_host_that_switches_the_line_stays_locked() {
    let (app, state) = window(Arc::new(NoOpenWith));
    assert_eq!(state, MenuState::Coming);
    let before = app.with_shell(|s| s.status().cloned());
    app.choose("other-view-dispatch");
    assert_eq!(app.with_shell(|s| s.status().cloned()), before);
}
