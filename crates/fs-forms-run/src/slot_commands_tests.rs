//! Tests of `SlotCommands` against the fake module. The command is `drawing.shape.add` of the description of fs-draw (`D1-drawing.toml`,
//! slot `create`). The block contract of fs-components 0.8.1 has no canvas block, so the stand-in is the slot `drop` of the block `board`,
//! whose `args` (`column`, `lane`, `after`, `before`) the fake module declares as the parameters of the command: the mechanism is the
//! one of every slot whose args are declared parameters (the canvas slots of the next contract differ only in the names).
//!
//! Pattern: none (tests).

use std::sync::Arc;

use crate::command_params::{declared, param};
use crate::slot_commands::{SlotAnswer, SlotCommands, SlotReport};
use crate::view::ActionView;
use crate::write::fixture::{FakeWriter, data, records};
use crate::write_gate::WriteGate;

const ADD: &str = "drawing.shape.add";
const PLACE: &str = "block:board/main";
const ADD_ARGS: [&str; 4] = ["column", "lane", "after", "before"];

fn row(slot: &str, command: &str) -> ActionView {
    ActionView {
        source: crate::SourceId::UNSAID,
        trigger: slot.into(),
        at: Some(PLACE.into()),
        command: command.into(),
        open: None,
        confirm: false,
        label: String::new(),
        hint: String::new(),
    }
}

fn commands(w: &Arc<FakeWriter>, rows: Vec<ActionView>, declare: bool) -> SlotCommands {
    let mut d = data();
    d.commands.push(ADD.to_owned());
    d.may.push(ADD.to_owned());
    let mut r = records(w, d);
    if declare {
        r.declared = vec![declared(
            ADD,
            ADD_ARGS
                .iter()
                .map(|n| param(n, ["column", "lane"].contains(n)))
                .collect(),
        )];
    }
    SlotCommands::new(Arc::new(WriteGate {
        source: crate::SourceId::UNSAID,
        records: Arc::new(r),
        actions: Arc::new(rows),
        form: "cards-in-columns".into(),
        block: "board".into(),
        place: PLACE.into(),
        after: crate::after_write::AfterWrite::default(),
        say: crate::write_gate::identity_say(),
    }))
}

fn rows() -> Vec<ActionView> {
    vec![row("drop", ADD)]
}

fn add_report() -> SlotReport {
    SlotReport::new("drop")
        .with("column", "c1")
        .with("lane", "1.5")
        .with("after", "a")
        .with("before", "40.25")
}

fn field_of(answer: &SlotAnswer) -> String {
    match answer {
        SlotAnswer::No(r) => r
            .refused()
            .params
            .iter()
            .find(|(k, _)| k == "field")
            .map(|(_, v)| v.clone())
            .unwrap_or_default(),
        other => panic!("not a refusal: {other:?}"),
    }
}

#[test]
fn a_report_reaches_the_bound_command_with_the_text_unchanged() {
    let w = Arc::new(FakeWriter::default());
    let answer = commands(&w, rows(), true).tell(&add_report());
    assert!(matches!(answer, SlotAnswer::Yes(_)), "{answer:?}");
    let calls = w.calls.lock().unwrap();
    assert_eq!((calls.len(), calls[0].command.as_str()), (1, ADD));
    let mut got = calls[0].args.clone();
    got.sort();
    let mut want: Vec<(String, String)> = [
        ("column", "c1"),
        ("lane", "1.5"),
        ("after", "a"),
        ("before", "40.25"),
    ]
    .iter()
    .map(|(a, b)| ((*a).to_owned(), (*b).to_owned()))
    .collect();
    want.sort();
    assert_eq!(
        got, want,
        "no argument dropped, renamed or turned into a float"
    );
}

#[test]
fn an_undeclared_argument_is_refused_with_its_name_and_nothing_is_sent() {
    let w = Arc::new(FakeWriter::default());
    let answer = commands(&w, rows(), true).tell(&add_report().with("colour", "red"));
    let SlotAnswer::No(r) = &answer else {
        panic!("{answer:?}")
    };
    assert_eq!(r.refused().code, "form-write-unknown");
    assert_eq!(field_of(&answer), "colour");
    assert!(w.calls.lock().unwrap().is_empty());
}

#[test]
fn a_missing_required_argument_is_refused_with_its_name_and_nothing_is_sent() {
    let w = Arc::new(FakeWriter::default());
    let report = SlotReport::new("drop").with("column", "c1");
    let answer = commands(&w, rows(), true).tell(&report);
    let SlotAnswer::No(r) = &answer else {
        panic!("{answer:?}")
    };
    assert_eq!(r.refused().code, "form-write-missing");
    assert!(w.calls.lock().unwrap().is_empty());
    // a report with no argument at all is refused too
    let none = commands(&w, rows(), true).tell(&SlotReport::new("drop"));
    assert!(matches!(none, SlotAnswer::No(_)));
}

#[test]
fn a_slot_no_row_binds_is_refused_as_unbound() {
    let w = Arc::new(FakeWriter::default());
    let answer = commands(&w, Vec::new(), true).tell(&add_report());
    let SlotAnswer::No(r) = &answer else {
        panic!("{answer:?}")
    };
    assert!(r.is_unbound());
    assert!(w.calls.lock().unwrap().is_empty());
}

#[test]
fn a_command_the_module_does_not_declare_does_not_break_the_window() {
    let w = Arc::new(FakeWriter::default());
    let answer = commands(&w, rows(), false).tell(&add_report());
    let SlotAnswer::No(r) = &answer else {
        panic!("{answer:?}")
    };
    assert!(r.is_unbound());
}

#[test]
fn the_refusal_of_the_module_is_passed_through_and_a_conflict_is_stale() {
    let w = Arc::new(FakeWriter::default());
    *w.refuse.lock().unwrap() = Some("drawing-locked".to_owned());
    let SlotAnswer::No(r) = commands(&w, rows(), true).tell(&add_report()) else {
        panic!("refused")
    };
    assert_eq!(r.refused().code, "drawing-locked");
    assert!(!r.is_stale());
    *w.refuse.lock().unwrap() = Some(crate::write::conflict::conflict_code());
    let SlotAnswer::No(r) = commands(&w, rows(), true).tell(&add_report()) else {
        panic!("refused")
    };
    assert!(r.is_stale(), "a stale revision is a refusal, never NotYet");
}

#[test]
fn a_module_that_cannot_answer_yet_is_not_yet() {
    let w = Arc::new(FakeWriter::default());
    *w.refuse.lock().unwrap() = Some("host-notice-data-unreachable".to_owned());
    assert_eq!(
        commands(&w, rows(), true).tell(&add_report()),
        SlotAnswer::NotYet
    );
}
