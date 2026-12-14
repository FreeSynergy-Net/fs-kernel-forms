//! The gestures that open a module form instead of their own dialog (`[form-by-kind]`): the gate asks the records for the form of
//! the command on the record ([`crate::Records::other_form`]) before it builds a question or calls the module, and TELLS it to open. It
//! never looks at the kind of the record itself.
//!
//! Pattern: Tell, don't ask (the records know the kind and the form; the gate only passes the gesture on).

use fs_components_core::form_write::{WriteDone, WriteRefused};

use super::WriteGate;
use crate::OtherForm;

impl WriteGate {
    /// The form the command of the gesture opens for `record`, when the records say so: the ONE action of the place and trigger.
    pub(super) fn other_form_of(&self, command: &str, record: Option<&str>) -> Option<OtherForm> {
        self.records.other_form(self.at(), command, record)
    }

    /// Opens `other`; the refusal of the owner is the refusal of the gesture (never silent).
    pub(super) fn open_other(other: &OtherForm) -> Result<WriteDone, WriteRefused> {
        other
            .open()
            .map(|()| WriteDone::default())
            .map_err(|code| WriteRefused::new(&code.code))
    }
}
