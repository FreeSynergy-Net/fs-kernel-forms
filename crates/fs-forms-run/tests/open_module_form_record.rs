//! The record form `ai-settings@1.0` of the module person (REAL `catalog/forms.json` and `catalog/commands.json`, copied to
//! `fixtures/person-ai/` from fs-module-person b2e111c): no `create` channel, four change commands bound, one record. The mode is
//! `Record`; each editable row is written through its own command by the same gate as a create; a refusal shows on that row.
//!
//! Pattern: Specification (the real declaration is the input; variants change one declared thing each).

mod record_form_common;

use fs_forms_run::{
    Access, FakeWindows, FormMode, MODULE_FORM_FIELD_AMBIGUOUS, MODULE_FORM_NEEDS_RECORD,
    MODULE_FORM_ROW_READ_ONLY, TestCatalog, WindowOwner, declared, param,
};
use fs_kernel_types::CheckedName as _;
use record_form_common::*;

#[test]
fn ai_settings_maps_the_four_fields_to_their_commands_and_holder_is_read_only() {
    let (_, records) = real(&ALL);
    let (fake, id) = open(records);
    let page = fake.module_form(&id).unwrap().page();
    assert_eq!(page.mode, FormMode::Record);
    assert!(
        page.revision.is_some(),
        "the page carries the record revision"
    );
    assert_eq!(page.notices.len(), 0);
    let mut names: Vec<&str> = page.rows.iter().map(|r| r.name.as_str()).collect();
    names.sort_unstable();
    let mut want = FIELDS.to_vec();
    want.sort_unstable();
    assert_eq!(names, want, "the five fields are the rows");
    let by = |n: &str| page.rows.iter().find(|r| r.name == n).unwrap();
    for (field, command) in [
        ("name", "person.ai.rename"),
        ("transport", "person.ai.set-transport"),
        ("model", "person.ai.set-model"),
        ("role", "person.ai.set-role"),
    ] {
        assert_eq!(by(field).command.as_deref(), Some(command), "{field}");
        assert!(by(field).editable);
    }
    assert!(!by("holder").editable && by("holder").command.is_none());
    assert_eq!(by("model").value, "small");
}

#[test]
fn a_reader_without_may_sees_every_row_read_only() {
    let (_, records) = real(&[]);
    let (fake, id) = open(records);
    assert!(all_read_only(&fake, &id));
    let err = fake.press_confirm_row(&id, "model").unwrap_err();
    assert_eq!(err.code, MODULE_FORM_ROW_READ_ONLY);
}

#[test]
fn two_commands_for_one_field_leave_it_read_only_and_say_so_once() {
    let mut form = form();
    form.map
        .push(("set-model-too".into(), vec!["person.ai.set-model-2".into()]));
    let mut cmds = commands();
    let mut twin = declared("person.ai.set-model-2", vec![param("model", false)]);
    twin.access = Some(Access::Write);
    twin.activity = Some("Update".into());
    cmds.push(twin);
    let (_, records) = with(
        form,
        cmds,
        &["person.ai.set-model", "person.ai.set-model-2"],
    );
    let (fake, id) = open(records);
    let page = fake.module_form(&id).unwrap().page();
    assert!(
        !page
            .rows
            .iter()
            .find(|r| r.name == "model")
            .unwrap()
            .editable
    );
    assert_eq!(page.notices.len(), 1);
    assert_eq!(page.notices[0].code, MODULE_FORM_FIELD_AMBIGUOUS);
    assert!(
        page.notices[0]
            .params
            .contains(&("field".into(), "model".into()))
    );
}

#[test]
fn a_command_with_two_parameters_does_not_make_a_row_editable() {
    let mut cmds = commands();
    for c in &mut cmds {
        if c.key.as_str() == "person.ai.set-model" {
            c.params.push(param("role", false));
        }
    }
    let (_, records) = with(form(), cmds, &ALL);
    let (fake, id) = open(records);
    let rows = editable(&fake, &id);
    assert!(rows.contains(&("model".to_owned(), false)));
    assert!(rows.contains(&("transport".to_owned(), true)));
}

#[test]
fn a_create_command_with_the_same_path_does_not_count() {
    let mut cmds = commands();
    for c in &mut cmds {
        if c.key.as_str() == "person.ai.set-role" {
            c.activity = Some("Create".into());
        }
    }
    let (_, records) = with(form(), cmds, &ALL);
    let (fake, id) = open(records);
    assert!(editable(&fake, &id).contains(&("role".to_owned(), false)));
}

#[test]
fn a_record_form_without_a_record_needs_one() {
    let (_, records) = real(&ALL);
    let fake = FakeWindows::new(TestCatalog::default()).serving(records);
    let err = fake.open_module_form(request(None)).unwrap_err();
    assert_eq!(err.code, MODULE_FORM_NEEDS_RECORD);
    assert!(err.params.contains(&("form".into(), "ai-settings".into())));
    assert_eq!(fake.open_now().len(), 0);
}

#[test]
fn confirming_a_row_writes_one_command_with_the_page_revision_and_reads_again() {
    let mut cmds = commands();
    for c in &mut cmds {
        c.expect = fs_module::Expect::Required;
    }
    let (module, records) = with(form(), cmds, &ALL);
    let (fake, id) = open(records);
    let session = fake.module_form(&id).unwrap();
    let rev = session.page().revision.clone();
    session.set_value("model", "large");
    fake.press_confirm_row(&id, "model").expect("accepted");
    {
        let seen = module.seen.lock().unwrap();
        assert_eq!(seen.len(), 1, "one write");
        let call = &seen[0];
        assert_eq!(call.command, "person.ai.set-model");
        assert_eq!(call.record.as_deref(), Some(RECORD));
        assert_eq!(call.args, vec![("model".to_owned(), "large".to_owned())]);
        assert_eq!(
            call.expect, rev,
            "the expectation is the revision the page showed"
        );
    }
    let page = session.page();
    assert_eq!(
        page.rows.iter().find(|r| r.name == "model").unwrap().value,
        "large"
    );
    assert_ne!(page.revision, rev, "the page was read again");
    assert!(!session.ended(), "the window stays open");
    // a second change of another row uses the new revision
    session.set_value("role", "chief");
    fake.press_confirm_row(&id, "role").expect("accepted");
    assert_eq!(module.seen.lock().unwrap().len(), 2);
}

#[test]
fn a_refusal_shows_on_that_row_and_the_window_stays_open() {
    let (module, records) = real(&ALL);
    *module.refuse.lock().unwrap() = Some("person-ai-model-unknown".into());
    let (fake, id) = open(records);
    let session = fake.module_form(&id).unwrap();
    session.set_value("model", "nonsense");
    let err = fake.press_confirm_row(&id, "model").unwrap_err();
    assert_eq!(err.code, "person-ai-model-unknown");
    let page = session.page();
    let row = |n: &str| page.rows.iter().find(|r| r.name == n).unwrap().clone();
    assert_eq!(row("model").refusal, Some(err));
    assert_eq!(row("model").value, "nonsense", "what was typed stays");
    assert!(row("role").refusal.is_none());
    assert!(!session.ended());
}

#[test]
fn a_read_command_with_the_field_as_its_one_parameter_does_not_make_a_row_editable() {
    let mut cmds = commands();
    for c in &mut cmds {
        if c.key.as_str() == "person.ai.set-model" {
            c.access = Some(Access::Read);
        }
    }
    let (_, records) = with(form(), cmds, &ALL);
    let (fake, id) = open(records);
    let rows = editable(&fake, &id);
    assert!(rows.contains(&("model".to_owned(), false)));
    assert!(
        rows.contains(&("transport".to_owned(), true)),
        "the others stay"
    );
    let page = fake.module_form(&id).unwrap().page();
    assert!(
        page.rows
            .iter()
            .find(|r| r.name == "model")
            .unwrap()
            .command
            .is_none()
    );
}

#[test]
fn a_field_mapped_by_two_channels_is_one_row_of_the_first_channel() {
    let mut form = form();
    form.map.push(("model-again".into(), vec!["model".into()]));
    let (_, records) = with(form, commands(), &ALL);
    let (fake, id) = open(records);
    let page = fake.module_form(&id).unwrap().page();
    assert_eq!(
        page.rows.iter().filter(|r| r.name == "model").count(),
        1,
        "one row, not two"
    );
    let row = page.rows.iter().find(|r| r.name == "model").unwrap();
    assert!(row.editable);
    assert_eq!(row.command.as_deref(), Some("person.ai.set-model"));
    assert!(page.notices.is_empty(), "no ambiguity: it is one field");
}
