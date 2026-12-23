//! Which data the mark is read from, what a command without a row does, and when the records are not wrapped at all.
//!
//! Pattern: none (tests).

use std::sync::Arc;

use fs_forms_bind::FormRef;
use fs_kernel_interfaces::forms::MarkKey;
use fs_kernel_types::ProviderName;
use fs_objects::UndoState;

use crate::by_kind_records::with_kinds;
use crate::form_at::{FormAt, SourceId};
use crate::form_data::{FormData, FormRecords};
use crate::kind_forms::KindForms;
use crate::other_form::{ModuleFormOpener, OtherForm};
use crate::records::{Records, SideItem};
use crate::view::Coded;
use crate::write::fixture::{FakeWriter, REMOVE, data, first, records};
use fs_kernel_decision::RequestAnswer;
use fs_kernel_types::Clock;

struct Nothing;
impl ModuleFormOpener for Nothing {
    fn open(&self, _: &ProviderName, _: &FormRef, _: &str) -> Result<(), Coded> {
        Ok(())
    }
}

/// An inner that answers `other_form` with a form of its own for every command.
struct Knows(FormRecords);
impl Records for Knows {
    fn other_form(&self, _: FormAt<'_>, _: &str, record: Option<&str>) -> Option<OtherForm> {
        Some(OtherForm::new(
            self.provider()?,
            FormRef::parse("inner.form@2.0").unwrap(),
            record.unwrap_or(""),
            Arc::new(Nothing),
        ))
    }
    crate::delegate_gestures_core!(me => me.0);
    fn provider(&self) -> Option<ProviderName> {
        self.0.provider()
    }
    fn forms(&self) -> Arc<Vec<FormData>> {
        self.0.forms()
    }
    fn side(&self) -> Vec<SideItem> {
        self.0.side()
    }
    fn module_words(&self) -> Option<Arc<dyn crate::module_words::ModuleWords>> {
        self.0.module_words()
    }
    fn history(&self) -> UndoState {
        self.0.history()
    }
    fn step_back(&self, redo: bool) -> RequestAnswer {
        self.0.step_back(redo)
    }
    fn changed(&self) -> u64 {
        self.0.changed()
    }
    fn reread(&self) -> Result<(), Coded> {
        self.0.reread()
    }
    fn clock(&self) -> Arc<dyn Clock> {
        self.0.clock()
    }
    fn is_sample(&self) -> bool {
        self.0.is_sample()
    }
    fn stale(&self) -> Option<String> {
        self.0.stale()
    }
    fn source_problems(&self) -> Vec<(u32, Coded)> {
        self.0.source_problems()
    }
    fn unavailable(&self) -> Option<String> {
        self.0.unavailable()
    }
}

/// The data of the fake module for the source `source`, with the record `first()` marked `core.ai`.
fn marked_data(source: u32) -> FormData {
    let mut d = data();
    d.source = source;
    let row = d
        .rows
        .iter_mut()
        .find(|r| r.key == first())
        .expect("a card");
    *row = row.clone().with_values("mark", &[("mark", "core.ai")]);
    d
}

fn kinds() -> KindForms {
    KindForms::of_rows(&[(
        REMOVE,
        MarkKey::ai(),
        FormRef::parse("tasks.ai.settings@1.0").unwrap(),
    )])
}

fn over(forms: Vec<FormData>, provider: &str) -> Arc<dyn Records> {
    let w = Arc::new(FakeWriter::default());
    let mut r = records(&w, forms[0].clone());
    r.forms = forms;
    r.provider = provider.to_owned();
    with_kinds(Arc::new(r), &kinds(), Some(Arc::new(Nothing)))
}

fn opens(r: &Arc<dyn Records>, source: u32) -> bool {
    let at = FormAt::new(SourceId::from_layout(source), "cards-in-columns");
    r.other_form(at, REMOVE, Some(&first())).is_some()
}

#[test]
fn the_mark_is_read_from_the_source_of_the_gesture_only() {
    let r = over(vec![marked_data(2)], "tasks");
    assert!(opens(&r, 2), "the source that has the record");
    assert!(
        !opens(&r, 1),
        "another source with the same key gives no form"
    );
}

#[test]
fn the_mark_of_the_shared_source_zero_serves_every_source() {
    let r = over(vec![marked_data(0)], "tasks");
    assert!(opens(&r, 1));
    assert!(opens(&r, 2));
}

#[test]
fn a_record_of_another_source_is_not_read_even_when_the_gesture_source_has_none() {
    let mut other = marked_data(2);
    other.rows.iter_mut().for_each(|r| {
        *r = r.clone().with_values("mark", &[("mark", "core.bot")]);
    });
    let r = over(vec![other, marked_data(1)], "tasks");
    assert!(opens(&r, 1), "source 1 says core.ai");
    assert!(!opens(&r, 2), "source 2 says core.bot");
}

#[test]
fn a_command_without_a_row_is_the_answer_of_the_inner_records() {
    let w = Arc::new(FakeWriter::default());
    let inner = Knows(records(&w, marked_data(0)));
    let r = with_kinds(Arc::new(inner), &kinds(), Some(Arc::new(Nothing)));
    let at = FormAt::new(SourceId::UNSAID, "cards-in-columns");
    let form = r
        .other_form(at, "card.claim", Some(&first()))
        .expect("the inner answers");
    assert_eq!(form.form().name, "inner.form");
    let own = r
        .other_form(at, REMOVE, Some(&first()))
        .expect("the row answers");
    assert_eq!(own.form().name, "tasks.ai.settings");
}

#[test]
fn without_rows_or_without_an_opener_the_records_are_not_wrapped() {
    let w = Arc::new(FakeWriter::default());
    let inner: Arc<dyn Records> = Arc::new(records(&w, marked_data(0)));
    let same = |a: &Arc<dyn Records>, b: &Arc<dyn Records>| {
        std::ptr::addr_eq(Arc::as_ptr(a), Arc::as_ptr(b))
    };
    let none = KindForms::of_rows(&[]);
    assert!(same(
        &inner,
        &with_kinds(inner.clone(), &none, Some(Arc::new(Nothing)))
    ));
    assert!(same(&inner, &with_kinds(inner.clone(), &kinds(), None)));
    assert!(!same(
        &inner,
        &with_kinds(inner.clone(), &kinds(), Some(Arc::new(Nothing)))
    ));
}

#[test]
fn without_a_provider_there_is_no_form() {
    let r = over(vec![marked_data(0)], "");
    assert!(r.provider().is_none());
    assert!(!opens(&r, 1));
}

#[test]
fn a_gesture_that_names_no_source_reads_the_mark_of_every_source() {
    let r = over(vec![marked_data(2)], "tasks");
    assert!(opens(&r, 0));
}
