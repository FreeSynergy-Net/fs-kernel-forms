//! Tests: entering a record by `activate` or `open` opens the scope a read command answers; a failure leaves the list.
//!
//! Pattern: Fake + Spy (tests).

use std::sync::{Arc, Mutex};

use fs_components_core::form_write::{FormWrite, Gesture};
use fs_forms_layout::CatalogRules;

use super::WriteGate;
use super::fire_tests::{PLACE, action};
use crate::command_params::{Access, declared, param};
use crate::form_at::SourceId;
use crate::form_data::{FormData, FormRecords};
use crate::view::Coded;
use crate::write::fixture::{data, first};
use crate::write::{Invocation, Writer};

const LIST: &str = "x.list";

#[derive(Debug, Default)]
struct Folders {
    /// The id the read command answers.
    answer: String,
    /// The code `open_scope` refuses with.
    refuse: Option<&'static str>,
    opened: Mutex<Vec<String>>,
    reloads: Mutex<usize>,
}

fn served() -> FormData {
    let mut d = data();
    d.commands.push(LIST.to_owned());
    let key = first();
    let row = d.rows.iter_mut().find(|r| r.key == key).expect("a row");
    row.may.push(LIST.to_owned());
    d
}

impl Writer for Folders {
    fn invoke(&self, _call: &Invocation) -> Result<(), Coded> {
        Ok(())
    }
    fn invoke_made(&self, _call: &Invocation) -> Result<Option<String>, Coded> {
        Ok(Some(self.answer.clone()))
    }
    fn open_scope(&self, _source: SourceId, _form: &str, scope: &str) -> Result<(), Coded> {
        if let Some(code) = self.refuse {
            return Err(Coded::new(code));
        }
        self.opened.lock().unwrap().push(scope.to_owned());
        Ok(())
    }
    fn reload(&self) -> Result<Vec<FormData>, Coded> {
        *self.reloads.lock().unwrap() += 1;
        Ok(vec![served()])
    }
}

fn gate(folders: &Arc<Folders>, trigger: &str, access: Access) -> WriteGate {
    let mut list = declared(LIST, vec![param("folder", false)]);
    list.access = Some(access);
    let records = Arc::new(FormRecords {
        provider: "x".into(),
        forms: vec![served()],
        writer: Some(folders.clone()),
        declared: vec![list],
        ..FormRecords::default()
    });
    WriteGate {
        source: SourceId::UNSAID,
        records,
        actions: Arc::new(vec![action(Some(PLACE), trigger, LIST)]),
        form: "cards-in-columns".into(),
        block: "grid".into(),
        place: PLACE.into(),
        after: crate::after_write::AfterWrite::default(),
        say: crate::write_gate::identity_say(),
    }
}

fn enter(folders: &Arc<Folders>, trigger: &str, access: Access) -> Result<(), String> {
    gate(folders, trigger, access)
        .fire(Gesture::new(trigger), Some(&first()), &[])
        .map(|_| ())
        .map_err(|why| why.code)
}

fn answering(scope: &str, refuse: Option<&'static str>) -> Arc<Folders> {
    Arc::new(Folders {
        answer: scope.to_owned(),
        refuse,
        ..Folders::default()
    })
}

#[test]
fn activate_and_open_show_the_scope_a_read_command_answers() {
    for trigger in ["activate", "open"] {
        let f = answering("folder?id=7", None);
        enter(&f, trigger, Access::Read).expect("runs");
        assert_eq!(*f.opened.lock().unwrap(), ["folder?id=7"], "{trigger}");
    }
}

#[test]
fn an_open_that_fails_is_refused_and_the_list_stays() {
    let f = answering("folder?id=7", Some("form-source-unknown-scope"));
    let records_before = gate(&f, "open", Access::Read).records.forms();
    let why = enter(&f, "open", Access::Read).expect_err("refused");
    assert_eq!(why, "form-source-unknown-scope");
    let after = gate(&f, "open", Access::Read).records.forms();
    assert_eq!(records_before[0].rows, after[0].rows);
}

#[test]
fn a_command_that_writes_or_answers_the_record_itself_opens_nothing() {
    let wrote = answering("folder?id=7", None);
    enter(&wrote, "activate", Access::Write).expect("runs");
    let same = answering(&first(), None);
    enter(&same, "activate", Access::Read).expect("runs");
    assert!(wrote.opened.lock().unwrap().is_empty() && same.opened.lock().unwrap().is_empty());
}

#[test]
fn only_the_rows_that_report_open_gain_the_slot() {
    let rules = crate::blocks::Blocks::rules();
    for block in ["grid", "table", "tree", "tile-grid"] {
        assert!(rules.slot_known(block, "open"), "{block}");
        assert!(rules.command_args(block, "open").is_some(), "{block}");
    }
    assert!(!rules.slot_known("card", "open"));
}
