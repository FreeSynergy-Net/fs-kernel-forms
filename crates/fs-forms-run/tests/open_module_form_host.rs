//! M1: `HostWindows::open_module_form` over fakes of its ports: a `Modules` that overrides `provider`, a `Surfaces` that keeps the
//! windows, and the REAL person form `me` (fixtures). Confirm = one gate call, `Confirmed`, the window quits; a refusal = `Refused`
//! and the code on the page; close = `Cancelled`; every outcome is told once; a `Modules` without `provider` is refused.

mod host_common;
mod module_form_common;

use std::sync::Arc;

use fs_forms_run::{
    Blocks, Coded, FakeModule, HoldCounts, HostWindows, MODULE_FORM_DONE, Module, Modules, Outcome,
    Records, Repaint, Surfaces, WindowId, WindowOwner,
};
use fs_kernel_types::ProviderName;
use host_common::{Files, Shown, Wakes, en};
use module_form_common::{Calls, Heard, me, me_create_real, module, request};

struct ByProvider(Arc<FakeModule>);
impl Modules for ByProvider {
    fn module(&self, _: &str) -> Result<Arc<dyn Module>, Coded> {
        Err(Coded::new("host-notice-module-not-installed"))
    }
    fn provider(&self, _: &ProviderName) -> Result<Arc<dyn Module>, Coded> {
        Ok(Arc::clone(&self.0) as Arc<dyn Module>)
    }
}

struct Setup {
    owner: HostWindows,
    shown: Arc<Shown>,
    writer: Arc<Calls>,
    heard: Arc<Heard>,
    id: WindowId,
}

fn setup(refuse: Option<&str>) -> Setup {
    let writer = Arc::new(Calls::default());
    *writer.refuse.lock().unwrap() = refuse.map(str::to_owned);
    let records: Arc<dyn Records> = module(me(), me_create_real(), Vec::new(), &writer);
    let module = FakeModule::new(
        Arc::new(HoldCounts::default()),
        Box::new(move |_| Arc::clone(&records)),
    );
    let shown = Arc::new(Shown::default());
    let owner = HostWindows::new(
        Arc::new(Blocks::standard()),
        en(),
        (
            Arc::new(Files),
            Arc::new(ByProvider(module)),
            Arc::clone(&shown) as Arc<dyn Surfaces>,
        ),
        Arc::new(Wakes::default()) as Arc<dyn Repaint>,
    );
    let heard = Arc::new(Heard::default());
    let req = request(me().form, &heard);
    let id = owner
        .open_module_form(req.clone())
        .expect("served")
        .id()
        .clone();
    assert_eq!(req.window_id(), id);
    Setup {
        owner,
        shown,
        writer,
        heard,
        id,
    }
}

fn windows(s: &Setup) -> usize {
    s.shown.widgets.lock().unwrap().len()
}

fn writes(s: &Setup) -> usize {
    s.writer.seen.lock().unwrap().len()
}

#[test]
fn a_confirm_is_one_gate_call_confirmed_once_and_the_window_quits() {
    let s = setup(None);
    assert_eq!(windows(&s), 1);
    s.owner.press_confirm(&s.id);
    assert_eq!((writes(&s), windows(&s)), (1, 0));
    assert_eq!(s.writer.seen.lock().unwrap()[0].command, "me.create");
    assert_eq!(s.heard.outcomes(), [Outcome::Confirmed]);
    // after the end: a second confirm and a close send and tell nothing
    s.owner.press_confirm(&s.id);
    assert!(s.owner.close(&s.id).is_err());
    assert_eq!((writes(&s), s.heard.outcomes().len()), (1, 1));
}

#[test]
fn a_refusal_is_refused_once_shown_on_the_page_and_ends_the_session() {
    let s = setup(Some("person-me-exists"));
    s.owner.press_confirm(&s.id);
    let told = s.heard.outcomes();
    let session = s
        .owner
        .module_form(&s.id)
        .expect("the window stays and shows the code");
    let notice = session.page().notice.expect("the code is on the page");
    assert!(
        matches!(told.as_slice(), [Outcome::Refused(c)] if *c == notice),
        "{told:?}"
    );
    // a Refused ends the session: no retry in this window, nothing is sent again, nobody is told again
    assert_eq!(session.confirm().unwrap_err().code, MODULE_FORM_DONE);
    s.owner.press_confirm(&s.id);
    s.owner.close(&s.id).unwrap();
    assert_eq!(
        (writes(&s), s.heard.outcomes().len(), windows(&s)),
        (1, 1, 0)
    );
}

#[test]
fn closing_is_cancelled_once_and_writes_nothing() {
    let s = setup(None);
    s.owner.close(&s.id).unwrap();
    assert_eq!(s.heard.outcomes(), [Outcome::Cancelled]);
    assert_eq!((writes(&s), windows(&s)), (0, 0));
    assert!(s.owner.close(&s.id).is_err());
    s.owner.press_confirm(&s.id);
    assert_eq!((writes(&s), s.heard.outcomes().len()), (0, 1));
}

#[test]
fn a_second_request_for_the_open_form_makes_no_second_window_and_hears_the_same_end() {
    let s = setup(None);
    let second = Arc::new(Heard::default());
    let again = s
        .owner
        .open_module_form(request(me().form, &second))
        .unwrap();
    assert_eq!((again.id(), windows(&s)), (&s.id, 1));
    s.owner.press_confirm(&s.id);
    assert_eq!((writes(&s), windows(&s)), (1, 0));
    assert_eq!(s.heard.outcomes(), [Outcome::Confirmed]);
    assert_eq!(second.outcomes(), [Outcome::Confirmed]);
}
