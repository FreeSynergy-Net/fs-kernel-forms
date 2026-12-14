//! FA-1: the sequencing of the first window of a run over the REAL form `me@1.0` of the person module: confirm, close and a refusal
//! each tell the observer once and end at the program window; a form that is not served never blocks the program.
//! Not proven here: that one event loop shows the first window and then the program window (no window is opened in these tests).

mod module_form_common;

use std::sync::Arc;

use fs_forms_run::{FirstAct, NoRecords, Outcome, Records, Step};
use module_form_common::{Calls, Heard, me, me_create_real, module, request};

fn act(refuse: Option<&str>) -> (FirstAct, Arc<Heard>, Arc<Calls>) {
    let writer = Arc::new(Calls::default());
    *writer.refuse.lock().unwrap() = refuse.map(str::to_owned);
    let records: Arc<dyn Records> = module(me(), me_create_real(), Vec::new(), &writer);
    let heard = Arc::new(Heard::default());
    let act = FirstAct::new(records, request(me().form, &heard));
    (act, heard, writer)
}

#[test]
fn the_first_window_shows_the_confirm_page_and_the_program_waits() {
    let (act, heard, writer) = act(None);
    let seq = act.begin();
    assert_eq!(seq.step(), Step::First);
    let page = seq.session().expect("started").page();
    assert_eq!(page.buttons().len(), 2, "confirm and cancel");
    assert!(heard.outcomes().is_empty() && writer.seen.lock().unwrap().is_empty());
}

#[test]
fn confirm_tells_confirmed_once_and_the_program_follows_when_the_window_is_gone() {
    let (act, heard, writer) = act(None);
    let seq = act.begin();
    seq.session().unwrap().confirm().expect("accepted");
    assert_eq!(
        seq.step(),
        Step::First,
        "the window quits itself, then it is gone"
    );
    assert_eq!(seq.window_closed(), Step::Program);
    assert_eq!(seq.window_closed(), Step::Program);
    assert_eq!(heard.outcomes(), vec![Outcome::Confirmed]);
    assert_eq!(seq.heard(), Some(Outcome::Confirmed));
    assert_eq!(writer.seen.lock().unwrap().len(), 1);
}

#[test]
fn closing_the_first_window_is_cancelled_once_and_the_program_follows() {
    let (act, heard, writer) = act(None);
    let seq = act.begin();
    assert_eq!(seq.window_closed(), Step::Program);
    seq.window_closed();
    assert_eq!(heard.outcomes(), vec![Outcome::Cancelled]);
    assert!(writer.seen.lock().unwrap().is_empty(), "nothing was sent");
}

#[test]
fn a_refusal_is_shown_and_the_program_follows_only_when_the_window_is_closed() {
    let (act, heard, _) = act(Some("denied"));
    let seq = act.begin();
    assert!(seq.session().unwrap().confirm().is_err());
    assert_eq!(seq.step(), Step::First, "the notice stays in the window");
    assert!(seq.session().unwrap().page().notice.is_some());
    assert_eq!(seq.window_closed(), Step::Program);
    let heard = heard.outcomes();
    assert!(matches!(heard.as_slice(), [Outcome::Refused(c)] if c.code == "denied"));
}

#[test]
fn a_form_the_module_does_not_serve_ends_refused_and_the_program_follows_at_once() {
    let heard = Arc::new(Heard::default());
    let records: Arc<dyn Records> = Arc::new(NoRecords);
    let seq = FirstAct::new(records, request(me().form, &heard)).begin();
    assert_eq!(seq.step(), Step::Program);
    assert!(seq.session().is_none());
    assert!(matches!(heard.outcomes().as_slice(), [Outcome::Refused(_)]));
}
