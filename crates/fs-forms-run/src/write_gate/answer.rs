//! What comes back from the records, as the write port wants it.
//!
//! Pattern: Adapter (`RequestAnswer` in, `WriteDone` or a refusal code out).

use fs_components_core::form_write::{WriteDone, WriteRefused};
use fs_kernel_decision::{RequestAnswer, Ruling};
use fs_kernel_types::contract_name::CheckedName;

use super::WriteGate;

/// What the caller of a gesture gets: the id of the record a call WITHOUT a record made (a create). A call on a record made nothing
/// new, whatever the module names.
pub(super) fn done(made: Option<String>, record: Option<&str>) -> WriteDone {
    WriteDone {
        record: made.filter(|_| record.is_none()),
        ..WriteDone::default()
    }
}

impl WriteGate {
    /// The answer of the records as the port wants it: accepted fires the observer, a refusal is its code, a question is its own code.
    pub(super) fn answer(&self, answer: RequestAnswer) -> Result<WriteDone, WriteRefused> {
        match answer {
            Ruling::Yes(_) => {
                self.after.fire();
                Ok(WriteDone::default())
            }
            Ruling::No(refusal) => Err(match crate::records::field_of(&refusal) {
                Some(field) => WriteRefused::at_field(refusal.code().as_str(), &field),
                None => WriteRefused::new(refusal.code().as_str()),
            }),
            // nobody owns the target: shown as the refusal `no-say` (the rule of the standard)
            Ruling::Nothing => Err(WriteRefused::new(fs_kernel_decision::NO_SAY.as_str())),
            // the gate asks no question of the reader: a question is a refusal with its own code, never a silent "unsupported"
            Ruling::NotYet(_) => Err(WriteRefused::new(
                fs_components_core::form_write::ASK_UNSUPPORTED,
            )),
        }
    }
}
