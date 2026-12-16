//! The port is asked with the referred type and record, a press runs the command once, a refusal is a sentence, a replayed click
//! runs nothing, and without a port nothing is drawn.
//!
//! Pattern: none (tests; a Test Double for the port).

use std::sync::atomic::{AtomicUsize, Ordering};

use fs_components_app::replay::parse;
use fs_components_app::{AppWidget, Element, Screen, Surface};
use fs_types::{BasicValue as _, Text, Translated};

use fs_components_words::{Locale, Readable};

use super::*;
use crate::form_data::FormRecords;
use crate::referenced::InvokeAction;
use crate::referenced::{NoReferencedActions, offer_records};
use crate::replaying::Replay;

/// What the fake port was asked, and how often its command ran.
#[derive(Default)]
struct Fake {
    asked: Arc<Mutex<Vec<(String, String)>>>,
    ran: Arc<AtomicUsize>,
    refuses: bool,
}

fn line(words: &str) -> Arc<dyn Readable> {
    Arc::new(Translated::plain(Text::parse(words).expect("a text")))
}

impl ReferencedActions for Fake {
    fn actions(&self, of: &TargetType, record: &RecordId) -> Vec<ReferencedAction> {
        self.asked
            .lock()
            .unwrap()
            .push((of.as_str().to_owned(), record.as_str().to_owned()));
        let (ran, refuses) = (self.ran.clone(), self.refuses);
        let install = move || {
            ran.fetch_add(1, Ordering::SeqCst);
            if refuses {
                crate::refused("not-allowed")
            } else {
                crate::accepted()
            }
        };
        vec![
            ReferencedAction::enabled(line("Install"), Arc::new(install)),
            ReferencedAction::disabled(line("Uninstall"), line("not installed")),
        ]
    }
}

/// The mounted detail page over `port`.
fn mounted(port: Arc<dyn ReferencedActions>) -> ReferencedPage {
    let records: Arc<FormRecords> = Arc::new(offer_records());
    let input = crate::block_input::input_for(&*records, ("detail-page", SourceId::UNSAID), &[]);
    ReferencedPage {
        inner: Arc::new(Blank),
        of: Arc::new(Window {
            port,
            records,
            feeds: Arc::default(),
            say: Arc::new(|key: &str| key.to_owned()),
            locale: Locale::english(),
            after: AfterWrite::default(),
            block: "detail-page".into(),
            source: SourceId::UNSAID,
        }),
        state: Arc::new(Mutex::new(State::new(input))),
    }
}

/// The component below: draws nothing.
struct Blank;

impl Mounted for Blank {
    fn refresh(&self, _input: FormInput) {}
}

impl BlincMounted for Blank {
    fn build(&self, _width: f32, _height: f32) -> Div {
        div()
    }
}

fn first_enabled(page: &ReferencedPage) -> (Arc<dyn InvokeAction>, u64) {
    let (groups, round) = page.groups();
    match groups[0].actions[0].state() {
        ActionState::Enabled(invoke) => (invoke.clone(), round),
        ActionState::Disabled(_) => panic!("the first action is enabled"),
    }
}

#[test]
fn the_port_is_asked_with_type_and_record_once_and_a_press_runs_once() {
    let fake = Fake::default();
    let (asked, ran) = (fake.asked.clone(), fake.ran.clone());
    let page = mounted(Arc::new(fake));
    let (invoke, round) = first_enabled(&page);
    let _ = page.build(600.0, 400.0);
    assert_eq!(
        *asked.lock().unwrap(),
        vec![("Package".to_owned(), "fs-maps".to_owned())]
    );
    assert_eq!(ran.load(Ordering::SeqCst), 0, "drawing runs nothing");
    press(&page.of, &page.state, round, &*invoke);
    // a second press of the same drawn button does nothing
    press(&page.of, &page.state, round, &*invoke);
    assert_eq!(ran.load(Ordering::SeqCst), 1);
    assert_eq!(lock(&page.state).refused, None);
    let _ = page.groups();
    assert_eq!(
        asked.lock().unwrap().len(),
        2,
        "asked again after the press"
    );
}

#[test]
fn a_refusal_is_a_sentence_and_never_the_code() {
    let fake = Fake {
        refuses: true,
        ..Fake::default()
    };
    let page = mounted(Arc::new(fake));
    let (invoke, round) = first_enabled(&page);
    press(&page.of, &page.state, round, &*invoke);
    let said = lock(&page.state).refused.clone().expect("said");
    assert!(
        said.contains(' ') && !said.contains("not-allowed"),
        "{said}"
    );
}

#[test]
fn a_replayed_press_runs_nothing() {
    let fake = Fake::default();
    let ran = fake.ran.clone();
    let page = mounted(Arc::new(fake));
    let (invoke, round) = first_enabled(&page);
    let _replay = Replay::begin();
    press(&page.of, &page.state, round, &*invoke);
    assert_eq!(ran.load(Ordering::SeqCst), 0);
    assert!(lock(&page.state).refused.is_some());
}

#[test]
fn without_a_port_nothing_is_asked_or_drawn() {
    let page = mounted(Arc::new(NoReferencedActions));
    assert!(page.groups().0.is_empty());
    assert!(lock(&page.state).refused.is_none());
}

struct Shown(ReferencedPage);

impl Surface for Shown {
    fn build(&self, width: f32, height: f32) -> Box<dyn Element> {
        Box::new(self.0.build(width, height))
    }
}

/// The button is in a real window and a replayed click reaches the guard: it runs nothing.
#[test]
#[cfg_attr(
    windows,
    ignore = "wgpu Validation Error on windows-2022 without a GPU adapter"
)]
fn a_click_of_a_steps_run_on_the_drawn_button_runs_nothing() {
    let fake = Fake::default();
    let ran = fake.ran.clone();
    let page = mounted(Arc::new(fake));
    let state = page.state.clone();
    let widget =
        AppWidget::new("t", vec![Screen::new("p", "p", Arc::new(Shown(page)))]).expect("a window");
    let plan = parse(
        r#"{"actions":[{"type":"pointer","id":"mouse","parameters":{"pointerType":"mouse"},"actions":[
        {"type":"pointerMove","origin":{"element-6066-11e4-a52e-4f735466cecf":"referenced-0-0"},"x":0,"y":0},
        {"type":"pointerDown","button":0},{"type":"pointerUp","button":0}]}]}"#,
    )
    .expect("a plan");
    let out = std::env::temp_dir().join(format!("fs-referenced-{}.png", std::process::id()));
    let played = crate::steps::play(&widget, &plan, (800, 500), &out, 2, 1);
    let _ = std::fs::remove_file(&out);
    match played {
        Ok(()) => {
            assert!(
                lock(&state).refused.is_some(),
                "the click reached the button"
            );
            assert_eq!(ran.load(Ordering::SeqCst), 0);
        }
        Err((why, _)) if why.to_lowercase().contains("adapter") => {
            eprintln!("skipped: no graphics adapter ({why})");
        }
        Err((why, code)) => panic!("{why} ({code})"),
    }
}
