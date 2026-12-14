//! The write gate of a module form window for ONE command: the same gate a command dialog uses (`create_ask`), so the expectation,
//! `in_person`, the declared parameters and the coded refusal are the gate's. The create command of a form has one gate; a record form
//! has one per row, made when that row is confirmed.
//!
//! Pattern: Factory (the one place that builds the gate of a module form window).

use std::sync::Arc;

use crate::after_write::AfterWrite;
use crate::form_at::SourceId;
use crate::records::Records;
use crate::view::ActionView;
use crate::write_gate::WriteGate;

/// The place of the page in the gate (the one action of the page is bound here).
pub(super) const PLACE: &str = "module-form";

/// The gate of the form `form` of `source` whose one action runs `command`.
pub(super) fn gate_of(
    records: Arc<dyn Records>,
    form: &str,
    source: SourceId,
    command: &str,
) -> WriteGate {
    let action = ActionView {
        trigger: "activate".to_owned(),
        source,
        at: Some(PLACE.to_owned()),
        command: command.to_owned(),
        open: None,
        confirm: false,
        label: String::new(),
        hint: String::new(),
    };
    WriteGate {
        records,
        actions: Arc::new(vec![action]),
        form: form.to_owned(),
        source,
        block: "empty-state".to_owned(),
        place: PLACE.to_owned(),
        after: AfterWrite::default(),
        say: Arc::new(|id: &str| id.to_owned()),
    }
}
