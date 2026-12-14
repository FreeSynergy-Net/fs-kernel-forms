//! OM-1 (trait only): the default of `WindowOwner::open_module_form` refuses on both owners; the null observer is silent; the
//! method is not reachable from `Sources` or a module port (A1).

#![allow(dead_code)]

mod host_common;
mod window_owner_common;

use std::sync::{Arc, Mutex};

use fs_forms_bind::FormRef;
use fs_forms_run::{
    FormOutcome, MODULE_FORM_UNSUPPORTED, NoOutcome, OpenModuleForm, Outcome, WindowId, WindowOwner,
};
use fs_types::{CheckedName, ProviderName};

fn request(outcome: Arc<dyn FormOutcome>) -> OpenModuleForm {
    let provider = ProviderName::parse("net.freesynergy.person").unwrap();
    let form = FormRef {
        name: "me".into(),
        major: 1,
        minor: 0,
    };
    OpenModuleForm::new(provider, form, outcome)
}

fn refuses(owner: &dyn WindowOwner) {
    let err = owner
        .open_module_form(request(Arc::new(NoOutcome)))
        .unwrap_err();
    assert_eq!(err.code, MODULE_FORM_UNSUPPORTED);
    assert!(owner.open_now().is_empty(), "nothing was opened");
}

#[test]
fn t1_the_default_refuses_on_fake_windows() {
    refuses(&window_owner_common::fake());
}

#[test]
fn t1_the_default_refuses_on_host_windows() {
    refuses(&*host_common::world().owner);
}

#[test]
fn the_window_id_is_stable_and_not_a_frontend_id() {
    let req = request(Arc::new(NoOutcome));
    assert_eq!(
        req.window_id().as_str(),
        "module-form/net.freesynergy.person/me@1.0"
    );
    assert_eq!(req.window_id(), request(Arc::new(NoOutcome)).window_id());
    assert_ne!(
        req.window_id(),
        WindowId::of("net.freesynergy.person", "me")
    );
}

#[derive(Default)]
struct Seen(Mutex<Vec<Outcome>>);

impl FormOutcome for Seen {
    fn done(&self, _id: &WindowId, outcome: Outcome) {
        self.0.lock().unwrap().push(outcome);
    }
}

#[test]
fn no_outcome_is_silent_and_a_real_observer_hears() {
    let id = WindowId::of("p", "e");
    NoOutcome.done(&id, Outcome::Cancelled);
    let seen = Seen::default();
    seen.done(&id, Outcome::Confirmed);
    assert_eq!(*seen.0.lock().unwrap(), vec![Outcome::Confirmed]);
}

/// A1: the trait `Sources` (what a module port or description reaches) has no method that returns a `WindowOwner` or takes an
/// `OpenModuleForm`; the only place that names the request is the owner trait and its own file.
#[test]
fn ta1_sources_cannot_reach_the_method() {
    let src = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let text = std::fs::read_to_string(src.join("sources.rs")).unwrap();
    for banned in ["WindowOwner", "OpenModuleForm", "open_module_form"] {
        assert!(!text.contains(banned), "sources.rs must not name {banned}");
    }
}
