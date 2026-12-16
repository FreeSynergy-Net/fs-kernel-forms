//! The joint MUSTs of the first-start window (CUT-first-start-workflow section 6) that this crate can prove: the yes comes only from the
//! host-drawn confirm (a pre-set confirm in a row, in sample data or in a description is ignored), the door's "human only" refusal is
//! shown and ends the window as `Refused`, one form is one window (the second request waits for the end), a picture/steps run never begins
//! a first act. Not proven here (the actor and `in_person` live in the kernel door, this crate's `Writer` carries neither): see CHECKLIST.md.
//!
//! Pattern: Specification (each MUST of the cut is one test).

mod module_form_common;

use std::sync::Arc;

use fs_forms_run::{
    FakeWindows, FirstAct, FormRow, NoSources, Outcome, Records, TestCatalog, WindowId,
    WindowOwner, run_code_with_first_act,
};
use module_form_common::{Calls, Heard, me, me_create_real, me_ref, module, request};

fn real(rows: Vec<FormRow>, writer: &Arc<Calls>) -> FakeWindows {
    FakeWindows::new(TestCatalog::default()).serving(module(me(), me_create_real(), rows, writer))
}

fn open(fake: &FakeWindows, heard: &Arc<Heard>) -> WindowId {
    fake.open_module_form(request(me_ref(), heard))
        .expect("served")
        .id()
        .clone()
}

#[test]
fn a_pre_set_confirm_in_a_row_or_the_data_is_ignored() {
    let (writer, heard) = (Arc::new(Calls::default()), Arc::new(Heard::default()));
    let rows = vec![FormRow::of(
        "me",
        &[
            ("id", "urn:uuid:1"),
            ("type", "Person"),
            ("confirm", "yes"),
            ("confirmed", "true"),
            ("in_person", "true"),
            ("answered", "true"),
            ("description", "confirm=yes"),
        ],
    )];
    let fake = real(rows, &writer);
    let id = open(&fake, &heard);
    // opening with a "yes" in the data writes nothing and tells nobody
    assert!(writer.seen.lock().unwrap().is_empty());
    assert_eq!(heard.outcomes().len(), 0);
    // typing the yes into any row changes nothing: no row is editable on a confirm-only form
    let session = fake.module_form(&id).unwrap();
    for name in ["confirm", "confirmed", "in_person", "answered"] {
        session.set_value(name, "yes");
    }
    assert!(session.page().rows.iter().all(|r| !r.editable));
    assert!(writer.seen.lock().unwrap().is_empty());
    assert_eq!(heard.outcomes().len(), 0);
    // only the confirm gesture writes, and it carries none of the pre-set words
    fake.press_confirm(&id).unwrap();
    let calls = writer.seen.lock().unwrap();
    assert_eq!(calls.len(), 1);
    assert!(calls[0].args.is_empty(), "{:?}", calls[0].args);
    assert_eq!(heard.outcomes(), [Outcome::Confirmed]);
}

#[test]
fn the_handle_of_the_open_window_has_no_confirm() {
    // `ModuleFormOpened` has only `id()`: this compiles only while nothing else is on it (a method added there must be added here)
    let (writer, heard) = (Arc::new(Calls::default()), Arc::new(Heard::default()));
    let fake = real(Vec::new(), &writer);
    let opened = fake
        .open_module_form(request(me_ref(), &heard))
        .expect("served");
    let _only: &WindowId = opened.id();
    assert!(writer.seen.lock().unwrap().is_empty() && heard.outcomes().is_empty());
}

#[test]
fn the_door_saying_human_only_is_shown_and_ends_the_window_as_refused() {
    let (writer, heard) = (Arc::new(Calls::default()), Arc::new(Heard::default()));
    *writer.refuse.lock().unwrap() = Some("human-only".to_owned());
    let fake = real(Vec::new(), &writer);
    let id = open(&fake, &heard);
    let err = fake.press_confirm(&id).unwrap_err();
    assert_eq!(err.code, "human-only");
    assert_eq!(heard.outcomes(), [Outcome::Refused(err.clone())]);
    assert_eq!(fake.module_form(&id).unwrap().page().notice, Some(err));
    assert_eq!(writer.seen.lock().unwrap().len(), 1, "no retry");
}

#[test]
fn two_requests_for_one_form_are_one_window_and_the_second_waits_for_the_end() {
    let (writer, first, second) = (
        Arc::new(Calls::default()),
        Arc::new(Heard::default()),
        Arc::new(Heard::default()),
    );
    let fake = real(Vec::new(), &writer);
    let id = open(&fake, &first);
    assert_eq!(open(&fake, &second), id, "the same window");
    assert_eq!(fake.open_now().len(), 1, "ONE window");
    assert!(first.outcomes().is_empty() && second.outcomes().is_empty());
    fake.press_confirm(&id).unwrap();
    assert_eq!(writer.seen.lock().unwrap().len(), 1, "one write");
    assert_eq!(first.outcomes(), [Outcome::Confirmed]);
    assert_eq!(
        second.outcomes(),
        [Outcome::Confirmed],
        "told once, the same"
    );
    assert!(fake.close(&id).is_err(), "the window is gone");
}

#[test]
fn a_waiting_request_hears_cancelled_when_the_window_is_closed() {
    let (writer, first, second) = (
        Arc::new(Calls::default()),
        Arc::new(Heard::default()),
        Arc::new(Heard::default()),
    );
    let fake = real(Vec::new(), &writer);
    let id = open(&fake, &first);
    open(&fake, &second);
    fake.close(&id).unwrap();
    assert_eq!(first.outcomes(), [Outcome::Cancelled]);
    assert_eq!(second.outcomes(), [Outcome::Cancelled]);
    assert!(writer.seen.lock().unwrap().is_empty());
}

/// The only driver that replays input here is `--steps` (it plays on a picture run). A picture run never begins a first act, so no replay
/// can reach the confirm of a form: the observer hears nothing and nothing is written, whatever the exit code.
#[test]
fn a_steps_run_never_begins_the_first_act_so_replayed_input_cannot_confirm() {
    let (writer, heard) = (Arc::new(Calls::default()), Arc::new(Heard::default()));
    let records: Arc<dyn Records> = module(me(), me_create_real(), Vec::new(), &writer);
    let act = FirstAct::new(records, request(me().form, &heard));
    let args: Vec<String> = [
        "--description",
        "/nonexistent-description",
        "--picture",
        "/nonexistent-dir/x.png",
        "--steps",
        "/nonexistent-dir/steps.json",
    ]
    .map(str::to_owned)
    .to_vec();
    let _code = run_code_with_first_act(&args, Arc::new(NoSources), &[], act);
    assert!(heard.outcomes().is_empty() && writer.seen.lock().unwrap().is_empty());
}
