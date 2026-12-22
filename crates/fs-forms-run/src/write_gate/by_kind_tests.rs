//! `[form-by-kind]` at the gate: a command that has a row for the kind of the chosen record opens that module form (no dialog of its
//! own, nothing sent to the module); a record of another kind, a window whose host cannot open a form and an owner that refuses keep or
//! say the normal way. No kind is named in the gate: the records answer.
//!
//! Pattern: none (tests; fakes for the opener and the module).

use std::sync::{Arc, Mutex};

use fs_components_core::form_write::{FormWrite, Gesture};
use fs_forms_bind::FormRef;
use fs_kernel_interfaces::forms::MarkKey;
use fs_kernel_types::ProviderName;

use super::WriteGate;
use super::fire_tests::{PLACE, action};
use crate::KindForms;
use crate::form_at::FormAt;
use crate::other_form::ModuleFormOpener;
use crate::view::Coded;
use crate::write::fixture::{FakeWriter, REMOVE, data, first, records, second};

#[derive(Default)]
struct Opened(Mutex<Vec<(String, String, String)>>, Option<&'static str>);

impl ModuleFormOpener for Opened {
    fn open(&self, provider: &ProviderName, form: &FormRef, record: &str) -> Result<(), Coded> {
        if let Some(code) = self.1 {
            return Err(Coded::new(code));
        }
        self.0
            .lock()
            .unwrap()
            .push((provider.to_string(), form.name.clone(), record.to_owned()));
        Ok(())
    }
}

fn form() -> FormRef {
    FormRef::parse("tasks.ai.settings@1.0").unwrap()
}

/// A gate over a card board whose first card is marked as an AI, with the row `REMOVE`, `core.ai` -> the form; `opener` may be none.
fn by_kind(w: &Arc<FakeWriter>, opener: Option<Arc<Opened>>) -> WriteGate {
    let mut d = data();
    d.commands.push(REMOVE.to_owned());
    let row = d
        .rows
        .iter_mut()
        .find(|r| r.key == first())
        .expect("the first card");
    row.may.push(REMOVE.to_owned());
    *row = row.clone().with_values("mark", &[("mark", "core.ai")]);
    let kinds = KindForms::of_rows(&[(REMOVE, MarkKey::ai(), form())]);
    WriteGate {
        source: crate::SourceId::UNSAID,
        records: crate::by_kind_records::with_kinds(
            Arc::new(records(w, d)),
            &kinds,
            opener.map(|o| o as Arc<dyn ModuleFormOpener>),
        ),
        actions: Arc::new(vec![action(Some(PLACE), "menu", REMOVE)]),
        form: "cards-in-columns".into(),
        block: "board".into(),
        place: PLACE.into(),
        after: crate::after_write::AfterWrite::default(),
        say: crate::write_gate::identity_say(),
    }
}

#[test]
fn the_row_of_the_kind_opens_the_module_form_and_sends_nothing() {
    let (w, opener) = (Arc::new(FakeWriter::default()), Arc::new(Opened::default()));
    let g = by_kind(&w, Some(opener.clone()));
    let at = FormAt::new(crate::SourceId::UNSAID, "cards-in-columns");
    assert!(g.records.other_form(at, REMOVE, Some(&first())).is_some());
    assert!(
        g.ask_of(Gesture::menu_entry(REMOVE), Some(&first()))
            .unwrap()
            .is_none()
    );
    g.fire(Gesture::menu_entry(REMOVE), Some(&first()), &[])
        .expect("opens");
    assert_eq!(
        *opener.0.lock().unwrap(),
        [(
            "tasks".to_owned(),
            "tasks.ai.settings".to_owned(),
            first().clone()
        )]
    );
    assert!(
        w.calls.lock().unwrap().is_empty(),
        "the module is not asked"
    );
}

#[test]
fn a_record_of_another_kind_keeps_the_normal_way() {
    let (w, opener) = (Arc::new(FakeWriter::default()), Arc::new(Opened::default()));
    let g = by_kind(&w, Some(opener.clone()));
    let at = FormAt::new(crate::SourceId::UNSAID, "cards-in-columns");
    assert!(g.records.other_form(at, REMOVE, Some(&second())).is_none());
    g.fire(Gesture::menu_entry(REMOVE), Some(&second()), &[])
        .ok();
    assert!(opener.0.lock().unwrap().is_empty());
}

#[test]
fn without_an_opener_the_window_keeps_the_normal_dialog() {
    let w = Arc::new(FakeWriter::default());
    let g = by_kind(&w, None);
    let at = FormAt::new(crate::SourceId::UNSAID, "cards-in-columns");
    assert!(g.records.other_form(at, REMOVE, Some(&first())).is_none());
}

#[test]
fn an_owner_that_refuses_is_the_refusal_of_the_gesture() {
    let w = Arc::new(FakeWriter::default());
    let opener = Arc::new(Opened(
        Mutex::default(),
        Some("host-notice-module-form-unsupported"),
    ));
    let g = by_kind(&w, Some(opener));
    let refused = g
        .fire(Gesture::menu_entry(REMOVE), Some(&first()), &[])
        .unwrap_err();
    assert_eq!(refused.code, "host-notice-module-form-unsupported");
    assert!(w.calls.lock().unwrap().is_empty());
}
