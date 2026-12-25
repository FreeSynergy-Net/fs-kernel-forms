//! OM-1 (trait only): the default of `WindowOwner::open_module_form` refuses on both owners; the null observer is silent; the
//! method is not reachable from `Sources` or a module port (A1). OM-2 (bodies, `FakeWindows`): T2 not served, T3 the page, T4 the write
//! path, T5 `Confirmed` once, T6 `Cancelled`, T7 `Refused`, N2 the type-level proof of A1.

#![allow(dead_code)]

mod host_common;
mod module_form_common;
mod window_owner_common;

use std::sync::{Arc, Mutex};

use module_form_common::{Calls, Heard, me_create, me_declared, me_ref, module, request as ask};

use fs_forms_bind::FormRef;
use fs_forms_run::{
    FakeWindows, FormMode, FormOutcome, MODULE_FORM_NOT_SERVED, MODULE_FORM_UNSUPPORTED, NoOutcome,
    OpenModuleForm, Outcome, PageButton, TestCatalog, WindowId, WindowOwner,
};
use fs_kernel_types::{CheckedName, ProviderName};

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

/// An owner that implements only what the contract requires: it has no body for `open_module_form`, so the default answers.
struct Bare;

impl WindowOwner for Bare {
    fn open(
        &self,
        _: fs_forms_run::OpenFrontend,
    ) -> Result<fs_forms_run::WindowOpened, fs_forms_run::Coded> {
        Err(fs_forms_run::Coded::new("x"))
    }
    fn close(&self, _: &WindowId) -> Result<(), fs_forms_run::Coded> {
        Ok(())
    }
    fn place(&self, _: &WindowId, _: fs_forms_run::Placement) -> Result<(), fs_forms_run::Coded> {
        Ok(())
    }
    fn use_frontend(&self, _: &WindowId, _: &str) -> Result<(), fs_forms_run::Coded> {
        Ok(())
    }
    fn open_now(&self) -> Vec<fs_forms_run::OpenedFrontend> {
        Vec::new()
    }
}

#[test]
fn t1_the_default_refuses_on_an_owner_without_a_body() {
    refuses(&Bare);
}

/// A `Modules` port that does not override `provider` is refused with the coded default and no window is made.
#[test]
fn t2_host_windows_over_a_port_without_provider_refuse() {
    let world = host_common::world();
    let err = world
        .owner
        .open_module_form(request(Arc::new(NoOutcome)))
        .unwrap_err();
    assert_eq!(err.code, fs_forms_run::MODULE_FORM_PROVIDER_UNSUPPORTED);
    assert!(world.owner.open_now().is_empty(), "nothing was opened");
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
    // the first window of a run (FA-1) is given by the composition root only: neither `Sources` nor the module port names it
    for file in ["sources.rs", "records.rs", "open_with.rs"] {
        let text = std::fs::read_to_string(src.join(file)).unwrap();
        for banned in [
            "FirstAct",
            "first_act",
            "Sequence",
            "FirstWindow",
            "first_window",
            "run_code_with_first_act",
        ] {
            assert!(!text.contains(banned), "{file} must not name {banned}");
        }
    }
}

/// N2: A1 proved by TYPE, beside the text check above. `Bare` implements `Sources` with its one required method, `connect`, and every
/// other method is called through `&dyn Sources` with its result bound to an explicit type: a method that came to take or return a
/// `WindowOwner` or an `OpenModuleForm` (or a new required method) breaks this file. The module port, `Records`, is pinned the same way
/// (a plain `Send + Sync` object whose `forms`, `side` and `module_words` answer data).
#[test]
fn ta1_no_method_of_sources_or_a_module_port_names_the_owner() {
    use fs_forms_run::{NoOpenWith, NoRecords, OpenWith, Records, SideItem, Sources};
    use std::path::Path;
    use std::sync::Arc;

    struct Bare;
    impl Sources for Bare {
        fn connect(
            &self,
            _: &str,
            _: Option<&Path>,
            _: &Path,
        ) -> Result<Arc<dyn Records>, fs_forms_run::Coded> {
            Ok(Arc::new(NoRecords))
        }
    }
    let sources: &dyn Sources = &Bare;
    let _dates: Arc<dyn fs_components_mf2::DateData> = sources.dates();
    let _reach: fs_forms_run::SettingsReach = sources.window_settings_reach();
    let _open_with: Arc<dyn OpenWith> = sources.open_with();
    let _look: Option<Arc<fs_settings::Settings>> = sources.look_settings();
    let _port: Option<Arc<dyn fs_forms_run::SettingsPort>> = sources.settings_port();
    let records: Arc<dyn Records> = sources.connect("x", None, Path::new("x")).unwrap();
    let _forms: Arc<Vec<fs_forms_run::FormData>> = records.forms();
    let _side: Vec<SideItem> = records.side();
    let _ = NoOpenWith;
}

fn served_fake(heard: &Arc<Heard>, writer: &Arc<Calls>) -> (FakeWindows, WindowId) {
    let _ = heard;
    let rows = vec![fs_forms_run::FormRow::of(
        "me",
        &[("id", "urn:uuid:1"), ("type", "Person")],
    )];
    let fake = FakeWindows::new(TestCatalog::default()).serving(module(
        me_declared(),
        me_create(),
        rows,
        writer,
    ));
    (fake, ask(me_ref(), heard).window_id())
}

#[test]
fn t2_a_form_that_is_not_served_is_refused_and_nothing_opens() {
    let heard = Arc::new(Heard::default());
    let fake = FakeWindows::new(TestCatalog::default());
    let err = fake.open_module_form(ask(me_ref(), &heard)).unwrap_err();
    assert_eq!(err.code, MODULE_FORM_NOT_SERVED);
    assert_eq!(
        err.params,
        [
            ("form".to_owned(), "me".to_owned()),
            ("version".to_owned(), "1.0".to_owned())
        ]
    );
    assert_eq!(fake.open_now(), vec![]);
    assert!(
        heard.outcomes().is_empty(),
        "nothing opened, nobody is told"
    );
}

#[test]
fn t3_a_confirm_only_form_shows_read_only_rows_and_two_buttons() {
    let (heard, writer) = (Arc::new(Heard::default()), Arc::new(Calls::default()));
    let (fake, id) = served_fake(&heard, &writer);
    let opened = fake.open_module_form(ask(me_ref(), &heard)).unwrap();
    assert_eq!(opened.id(), &id);
    assert_eq!(fake.open_now().len(), 1);
    let page = fake.module_form(&id).unwrap().page();
    assert_eq!(page.mode, FormMode::Confirm, "no fields: confirm only");
    assert_eq!(page.title.as_str(), "me.create");
    assert!(page.rows.len() == 2 && page.rows.iter().all(|r| !r.editable));
    assert_eq!(page.buttons(), [PageButton::Confirm, PageButton::Cancel]);
    // the same form twice is the same window: the second request waits for the end of the first (single instance)
    assert_eq!(
        fake.open_module_form(ask(me_ref(), &heard)).unwrap().id(),
        &id
    );
    assert_eq!(fake.open_now().len(), 1);
}

#[test]
fn t4_t5_confirm_goes_through_the_write_path_once_and_the_observer_hears_confirmed_once() {
    let (heard, writer) = (Arc::new(Heard::default()), Arc::new(Calls::default()));
    let (fake, id) = served_fake(&heard, &writer);
    fake.open_module_form(ask(me_ref(), &heard)).unwrap();
    fake.press_confirm(&id).unwrap();
    {
        let calls = writer.seen.lock().unwrap();
        assert_eq!(calls.len(), 1, "one write");
        assert_eq!(
            (
                calls[0].command.as_str(),
                calls[0].record.clone(),
                calls[0].args.len()
            ),
            ("me.create", None, 0)
        );
    }
    assert_eq!(heard.outcomes(), [Outcome::Confirmed]);
    assert!(
        fake.open_now().is_empty(),
        "the window leaves after the confirm"
    );
    assert!(
        fake.press_confirm(&id).is_err(),
        "a second confirm finds no window"
    );
    assert!(fake.close(&id).is_err());
    assert_eq!(heard.outcomes().len(), 1, "told exactly once");
    assert_eq!(writer.seen.lock().unwrap().len(), 1);
}

#[test]
fn t6_closing_without_a_confirm_is_cancelled_once() {
    let (heard, writer) = (Arc::new(Heard::default()), Arc::new(Calls::default()));
    let (fake, id) = served_fake(&heard, &writer);
    fake.open_module_form(ask(me_ref(), &heard)).unwrap();
    fake.close(&id).unwrap();
    assert_eq!(heard.outcomes(), [Outcome::Cancelled]);
    assert!(
        writer.seen.lock().unwrap().is_empty(),
        "nothing was written"
    );
    assert!(fake.close(&id).is_err());
    assert_eq!(heard.outcomes().len(), 1);
}

#[test]
fn t7_a_refusal_of_the_module_is_told_once_and_shown_in_the_window() {
    let (heard, writer) = (Arc::new(Heard::default()), Arc::new(Calls::default()));
    *writer.refuse.lock().unwrap() = Some("person-not-yours".to_owned());
    let (fake, id) = served_fake(&heard, &writer);
    fake.open_module_form(ask(me_ref(), &heard)).unwrap();
    let err = fake.press_confirm(&id).unwrap_err();
    let told = heard.outcomes();
    assert!(
        matches!(told.as_slice(), [Outcome::Refused(c)] if *c == err),
        "{told:?} {err:?}"
    );
    let page = fake.module_form(&id).unwrap().page();
    assert_eq!(
        page.notice.as_ref(),
        Some(&err),
        "the window shows the code"
    );
    // answered: closing now tells nothing more, and no second write goes out
    assert_eq!(
        fake.press_confirm(&id).unwrap_err().code,
        fs_forms_run::MODULE_FORM_DONE
    );
    fake.close(&id).unwrap();
    assert_eq!(heard.outcomes().len(), 1);
    assert_eq!(writer.seen.lock().unwrap().len(), 1);
}
