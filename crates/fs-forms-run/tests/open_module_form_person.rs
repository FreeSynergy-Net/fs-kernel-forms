//! T8: the REAL form `me@1.0.0` of the module person (`catalog/forms.json` and `catalog/commands.json` of fs-module-person at
//! `9c3e0825b9fdf9de073da1b44eaba41a0657176a`, copied to `fixtures/person/`), read the way the starter reads them, put into the
//! records of a fake owner, then T4-T6 with it: confirm runs `me.create` once and the observer hears `Confirmed` once; closing is
//! `Cancelled`; a refusal is `Refused`.
//!
//! Pattern: Specification (the real declaration is the input, no hand-built map).

mod module_form_common;

use std::sync::Arc;

use fs_forms_run::{FakeWindows, FormMode, Outcome, TestCatalog, WindowId, WindowOwner};
use module_form_common::{Calls, Heard, me, me_create_real as me_create, module, request};

fn open(writer: &Arc<Calls>, heard: &Arc<Heard>) -> (FakeWindows, WindowId) {
    let fake = FakeWindows::new(TestCatalog::default()).serving(module(
        me(),
        me_create(),
        Vec::new(),
        writer,
    ));
    let opened = fake
        .open_module_form(request(me().form, heard))
        .expect("the real form is served");
    (fake, opened.id().clone())
}

#[test]
fn t8_the_real_person_form_is_confirm_only_and_runs_me_create_once() {
    let (writer, heard) = (Arc::new(Calls::default()), Arc::new(Heard::default()));
    let (fake, id) = open(&writer, &heard);
    let page = fake.module_form(&id).unwrap().page();
    assert_eq!(
        (page.mode, page.title.as_str()),
        (FormMode::Confirm, "person.cmd.me-create")
    );
    fake.press_confirm(&id).unwrap();
    {
        let calls = writer.seen.lock().unwrap();
        assert_eq!(
            (calls.len(), calls[0].command.as_str(), calls[0].args.len()),
            (1, "me.create", 0)
        );
    }
    assert_eq!(heard.outcomes(), [Outcome::Confirmed]);
}

#[test]
fn t8_closing_the_real_person_form_is_cancelled_and_a_refusal_is_refused() {
    let (writer, heard) = (Arc::new(Calls::default()), Arc::new(Heard::default()));
    let (fake, id) = open(&writer, &heard);
    fake.close(&id).unwrap();
    assert_eq!(heard.outcomes(), [Outcome::Cancelled]);
    assert!(writer.seen.lock().unwrap().is_empty());

    let (writer, heard) = (Arc::new(Calls::default()), Arc::new(Heard::default()));
    *writer.refuse.lock().unwrap() = Some("person-me-exists".to_owned());
    let (fake, id) = open(&writer, &heard);
    let err = fake.press_confirm(&id).unwrap_err();
    assert_eq!(heard.outcomes(), [Outcome::Refused(err)]);
}
