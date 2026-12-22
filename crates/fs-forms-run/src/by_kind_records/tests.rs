//! The records that answer `other_form` from the rows of `[form-by-kind]` and the `mark` of the record; everything else is the inner
//! records. A row for another command, a record without a mark and an unknown record never open a form.
//!
//! Pattern: none (tests).

use std::sync::Arc;

use fs_forms_bind::FormRef;
use fs_kernel_interfaces::forms::MarkKey;
use fs_kernel_types::ProviderName;

use super::with_kinds;
use crate::form_at::{FormAt, SourceId};
use crate::kind_forms::KindForms;
use crate::other_form::ModuleFormOpener;
use crate::view::Coded;
use crate::write::fixture::{FakeWriter, REMOVE, data, first, records, second};

mod sources;

struct Nothing;
impl ModuleFormOpener for Nothing {
    fn open(&self, _: &ProviderName, _: &FormRef, _: &str) -> Result<(), Coded> {
        Ok(())
    }
}

fn marked() -> Arc<dyn crate::Records> {
    let mut d = data();
    let row = d
        .rows
        .iter_mut()
        .find(|r| r.key == first())
        .expect("a card");
    *row = row.clone().with_values("mark", &[("mark", "core.ai")]);
    let w = Arc::new(FakeWriter::default());
    let kinds = KindForms::of_rows(&[(
        REMOVE,
        MarkKey::ai(),
        FormRef::parse("tasks.ai.settings@1.0").unwrap(),
    )]);
    with_kinds(Arc::new(records(&w, d)), &kinds, Some(Arc::new(Nothing)))
}

#[test]
fn only_the_command_of_the_row_and_the_marked_record_have_another_form() {
    let r = marked();
    let at = FormAt::new(SourceId::UNSAID, "cards-in-columns");
    let form = r
        .other_form(at, REMOVE, Some(&first()))
        .expect("the marked record");
    assert_eq!(form.form().name, "tasks.ai.settings");
    assert!(
        r.other_form(at, REMOVE, Some(&second())).is_none(),
        "no mark"
    );
    assert!(
        r.other_form(at, "card.claim", Some(&first())).is_none(),
        "another command"
    );
    assert!(r.other_form(at, REMOVE, None).is_none(), "no record");
    assert!(
        r.other_form(at, REMOVE, Some("nobody")).is_none(),
        "unknown record"
    );
}

#[test]
fn the_rest_is_the_inner_records() {
    let r = marked();
    assert_eq!(r.forms().len(), 1);
    assert_eq!(
        r.provider().map(|p| p.to_string()),
        Some("tasks".to_owned())
    );
}
