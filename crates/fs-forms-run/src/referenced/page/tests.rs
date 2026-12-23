//! The port is asked with the referred type and record, a press runs the command once, a refusal is a sentence, a replayed click
//! runs nothing, and without a port nothing is drawn.
//!
//! Pattern: none (tests; a Test Double for the port).

use std::sync::atomic::{AtomicUsize, Ordering};

use fs_kernel_decision::{NO_SAY, Refusal, Ruling};
use fs_kernel_types::{BasicValue as _, ObjectName, Text, TextObject, Translated};

use fs_components_words::{Locale, Readable};

use super::*;
use crate::form_data::FormRecords;
use crate::referenced::{Companion, Companions, InvokeAction};
use crate::referenced::{NoReferencedActions, offer_records};
use crate::replaying::Replay;

/// What the fake port was asked, and how often its command ran.
#[derive(Default)]
struct Fake {
    asked: Arc<Mutex<Vec<(String, String)>>>,
    ran: Arc<AtomicUsize>,
    refuses: bool,
    /// The sentence of its own the refusal carries.
    says: Option<&'static str>,
    brings: bool,
    /// The records of the set each run was handed.
    got: Arc<Mutex<Vec<Vec<String>>>>,
    /// Refuses with `set-changed` and no sentence of its own.
    changed: bool,
}

fn plain(words: &str) -> Translated<Text> {
    Translated::plain(Text::parse(words).expect("a text"))
}

fn line(words: &str) -> Arc<dyn Readable> {
    Arc::new(plain(words))
}

impl ReferencedActions for Fake {
    fn actions(&self, of: &TargetType, record: &RecordId) -> Vec<ReferencedAction> {
        self.asked
            .lock()
            .unwrap()
            .push((of.as_str().to_owned(), record.as_str().to_owned()));
        let (ran, refuses, says) = (self.ran.clone(), self.refuses, self.says);
        let (got, changed) = (self.got.clone(), self.changed);
        let install = move |shown: &Companions| {
            ran.fetch_add(1, Ordering::SeqCst);
            got.lock().unwrap().push(
                shown
                    .all()
                    .iter()
                    .map(|c| c.record().as_str().to_owned())
                    .collect(),
            );
            if changed {
                return crate::refused("set-changed");
            }
            if let Some(words) = says {
                let name = ObjectName::parse("fake.refusal").expect("a name");
                Ruling::No(Refusal::new(NO_SAY, TextObject::new(name, plain(words))))
            } else if refuses {
                crate::refused("not-allowed")
            } else {
                crate::accepted()
            }
        };
        let mut first = ReferencedAction::enabled(line("Install"), Arc::new(install));
        if self.brings {
            first = first
                .bringing(Companions::new(["fs-starter", "fs-maps-data"].map(
                    |name| Companion::new(RecordId::parse(name).expect("an id"), line(name)),
                )));
        }
        vec![
            first,
            ReferencedAction::disabled(line("Uninstall"), line("not installed")),
        ]
    }
}

/// The mounted detail page over `port`.
fn mounted(port: Arc<dyn ReferencedActions>) -> ReferencedPage {
    mounted_in(port, Locale::english())
}

/// The mounted detail page over `port`, in the language `locale`.
fn mounted_in(port: Arc<dyn ReferencedActions>, locale: Locale) -> ReferencedPage {
    let records: Arc<FormRecords> = Arc::new(offer_records());
    let input = crate::block_input::input_for(&*records, ("detail-page", SourceId::UNSAID), &[]);
    let seen = input.clone();
    let made = DrawCtx::new(
        fs_components_core::form_view::PlaceInfo::default(),
        (fs_components_styles::StyleId::Admin, false),
        Arc::new(|k: &str| k.to_owned()),
        locale.clone(),
        Arc::new(fs_components_core::form_write::NoWrite),
        Arc::new(move || seen.clone()),
    );
    ReferencedPage {
        inner: Arc::new(Blank),
        of: Arc::new(Window {
            port,
            records,
            feeds: Arc::default(),
            say: Arc::new(|key: &str| key.to_owned()),
            locale,
            after: AfterWrite::default(),
            block: "detail-page".into(),
            source: SourceId::UNSAID,
            run: Arc::new(FireRow::in_window(&made)),
            made,
        }),
        state: Arc::new(Mutex::new(State::new(input))),
        scroll: Arc::default(),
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

/// One press, then what the next build of the window does once the answer is there.
fn pressed(page: &ReferencedPage, round: u64, invoke: &Arc<dyn InvokeAction>, shown: Companions) {
    press(
        &page.of,
        &page.state,
        round,
        "Install".to_owned(),
        (invoke.clone(), shown),
    );
    answered(page);
}

fn answered(page: &ReferencedPage) {
    loop {
        let running = lock(&page.state).running.clone();
        match running {
            Some(running) if !running.answered() => std::thread::yield_now(),
            _ => break,
        }
    }
    settle(&page.of, &page.state);
}

#[test]
fn while_the_command_runs_the_window_is_free_and_a_second_press_runs_nothing() {
    let page = mounted(Arc::new(Fake::default()));
    let (go, wait) = std::sync::mpsc::channel::<()>();
    let wait = std::sync::Mutex::new(wait);
    let invoke: Arc<dyn InvokeAction> = Arc::new(move |_: &Companions| {
        let _ = wait.lock().unwrap().recv();
        crate::accepted()
    });
    let (_, round) = page.groups();
    let none = Companions::default;
    press(
        &page.of,
        &page.state,
        round,
        "Install".to_owned(),
        (invoke.clone(), none()),
    );
    let now = lock(&page.state).round;
    let _ = page.build(600.0, 400.0);
    press(
        &page.of,
        &page.state,
        now,
        "Install".to_owned(),
        (invoke, none()),
    );
    assert_eq!(lock(&page.state).round, now, "the second press is ignored");
    assert!(lock(&page.state).said.is_none(), "nothing has ended yet");
    go.send(()).unwrap();
    answered(&page);
    assert_eq!(lock(&page.state).said.as_deref(), Some("Install: done."));
    assert!(lock(&page.state).running.is_none());
}

#[test]
fn a_command_that_dies_leaves_no_page_busy_for_ever() {
    let page = mounted(Arc::new(Fake::default()));
    let invoke: Arc<dyn InvokeAction> =
        Arc::new(|_: &Companions| -> fs_kernel_decision::RequestAnswer {
            panic!("the module connection broke")
        });
    let (_, round) = page.groups();
    pressed(&page, round, &invoke, Companions::default());
    assert!(lock(&page.state).running.is_none());
    assert_eq!(
        lock(&page.state).said.as_deref(),
        Some("It is not known yet how it ended. Look again later")
    );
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
    pressed(&page, round, &invoke, Companions::default());
    // a second press of the same drawn button does nothing
    pressed(&page, round, &invoke, Companions::default());
    assert_eq!(ran.load(Ordering::SeqCst), 1);
    assert_eq!(lock(&page.state).said.as_deref(), Some("Install: done."));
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
    pressed(&page, round, &invoke, Companions::default());
    let said = lock(&page.state).said.clone().expect("said");
    assert!(
        said.contains(' ') && !said.contains("not-allowed"),
        "{said}"
    );
}

#[test]
fn a_refusal_that_brings_its_own_sentence_shows_it() {
    let page = mounted(Arc::new(Fake {
        says: Some("The disk is full"),
        ..Fake::default()
    }));
    let (invoke, round) = first_enabled(&page);
    pressed(&page, round, &invoke, Companions::default());
    assert_eq!(lock(&page.state).said.as_deref(), Some("The disk is full"));
}

#[test]
fn a_replayed_press_runs_nothing() {
    let fake = Fake::default();
    let ran = fake.ran.clone();
    let page = mounted(Arc::new(fake));
    let (invoke, round) = first_enabled(&page);
    let _replay = Replay::begin();
    pressed(&page, round, &invoke, Companions::default());
    assert_eq!(ran.load(Ordering::SeqCst), 0);
    assert!(lock(&page.state).said.is_some());
}

#[test]
fn without_a_port_nothing_is_asked_or_drawn() {
    let page = mounted(Arc::new(NoReferencedActions));
    assert!(page.groups().0.is_empty());
    assert!(lock(&page.state).said.is_none());
}

mod confirm;
mod confirm_count;
mod footer;
mod window;

#[test]
fn no_answer_is_not_said_to_be_a_refusal() {
    let page = mounted(Arc::new(Fake::default()));
    let said = page.of.sentence(&Ruling::Nothing).expect("a sentence");
    assert_eq!(said, "That did not apply here: nothing was done.");
}

#[test]
fn an_action_that_brings_an_empty_set_says_so() {
    let page = mounted(Arc::new(Fake::default()));
    let head = page.of.head("Install", &Companions::default());
    assert!(head.ends_with("brings nothing else."), "{head}");
}
