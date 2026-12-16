//! The confirm of ONE row of a record form: one write of the command bound to the field through the same gate as the create, then the
//! record is read again.
//!
//! Pattern: Command (the command of the row) carried out by the gate; part of the session (child module of `session`).

use std::sync::Arc;

use fs_components_core::form_write::{FormWrite, Gesture, WriteArg};

use super::{ModuleFormSession, coded, lock};
use crate::module_form::gate_of::gate_of;
use crate::module_form::record::RecordRead;
use crate::module_form::{MODULE_FORM_DONE, MODULE_FORM_ROW_READ_ONLY};
use crate::view::Coded;

impl ModuleFormSession {
    /// The person confirmed the row `field` of a record form: ONE write of its command through the same gate as `confirm` (the page's record
    /// revision is the expectation, `in_person` and the refusal are the gate's), then the record is read again. The window stays open;
    /// a refusal shows on THAT row (and is returned).
    ///
    /// # Errors
    /// `host-notice-module-form-done` when the window has ended; `host-notice-module-form-row-read-only{form, field}` for a row that
    /// is not editable (nothing is sent); else the code the module or the door refused with.
    pub(crate) fn confirm_row_gesture(&self, field: &str) -> Result<(), Coded> {
        if self.ended() {
            return Err(Coded::new(MODULE_FORM_DONE));
        }
        let read_only = || {
            Coded::new(MODULE_FORM_ROW_READ_ONLY)
                .with("form", self.form.clone())
                .with("field", field.to_owned())
        };
        let (command, value) = lock(&self.page)
            .rows
            .iter()
            .find(|r| r.name == field)
            .and_then(|r| r.command.clone().map(|c| (c, r.value.clone())))
            .ok_or_else(read_only)?;
        let record = lock(&self.record).clone().ok_or_else(read_only)?;
        let gate = gate_of(
            Arc::clone(&self.gate.records),
            &self.form,
            record.source,
            &command,
        );
        let done = gate.fire(
            Gesture::new("activate").answered(),
            Some(&record.id),
            &[WriteArg::text(field, &value)],
        );
        let refusal = done.err().map(|why| coded(&why));
        self.show_again(&record, field, refusal.as_ref(), &value);
        refusal.map_or(Ok(()), Err)
    }

    /// The page after a confirm of the row `field`: the record read again; `refusal` is shown on that row, which keeps what was typed
    /// unless the record changed under it (then the typed text belongs to the old record).
    fn show_again(&self, was: &RecordRead, field: &str, refusal: Option<&Coded>, typed: &str) {
        match was.again(&*self.gate.records) {
            Ok(fresh) => {
                let mut rows = fresh.rows();
                if let Some(row) = rows.iter_mut().find(|r| r.name == field) {
                    row.refusal = refusal.cloned();
                    if refusal.is_some_and(|c| !crate::write::conflict::is_conflict(c))
                        && row.editable
                    {
                        typed.clone_into(&mut row.value);
                    }
                }
                let mut page = lock(&self.page);
                page.rows = rows;
                page.revision.clone_from(&fresh.revision);
                page.notice = None;
                drop(page);
                *lock(&self.record) = Some(fresh);
            }
            Err(code) => lock(&self.page).notice = Some(code),
        }
    }
}
