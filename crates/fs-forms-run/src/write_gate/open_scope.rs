//! Entering a record: `activate` or `open` of a row runs a command that only READS and answers another id than the record it was
//! asked about; that answer names the scope the list of the place shows next (`files.list` answers `folder?id=...`).
//!
//! Pattern: Specification (when an answer is a scope), then a request to the records.

use fs_components_core::form_write::{Gesture, WriteRefused, trigger};

use super::WriteGate;
use crate::command_params::Access;

impl WriteGate {
    /// Opens the scope `answer` names; a refusal is the sentence of the reader and leaves the list as it was.
    pub(super) fn open_named(
        &self,
        gesture: Gesture<'_>,
        record: Option<&str>,
        command: &str,
        answer: Option<&str>,
    ) -> Result<(), WriteRefused> {
        let enters = [trigger::ACTIVATE, trigger::OPEN].contains(&gesture.trigger);
        let Some(scope) = answer.filter(|a| enters && record.is_some() && Some(*a) != record)
        else {
            return Ok(());
        };
        let decl = self.records.command_decl(self.source, command);
        if decl.is_none_or(|d| d.access != Some(Access::Read)) {
            return Ok(());
        }
        self.answer(self.records.open_scope(self.at(), scope))?;
        Ok(())
    }
}
