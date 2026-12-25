//! One record of a record form as the module serves it now: the page of the form for the scope = the record id (the same read path as any
//! form source, `Records::page`), the revision of the record, and the rows made from both. A row is editable only through the command that
//! `FieldCommands` names AND that the record lists in its `may` (the server's answer; the holder only). Reading it again after a write
//! is [`RecordRead::again`]; what the person sees is always a fresh read.
//!
//! Pattern: Value Object (one read of one record); the rights stay in the door: `may` is shown, never decided here.

use fs_components_core::form_read::FormRow;
use fs_components_words::TextId;
use fs_forms_bind::ModuleForm;
use fs_kernel_interfaces::module::RevisionToken;

use super::field_commands::FieldCommands;
use super::page::PageRow;
use crate::form_at::{FormAt, SourceId};
use crate::records::Records;
use crate::view::Coded;
use crate::write_gate::{DialogKey, Pin};

/// One read of the record `id` of a record form.
#[derive(Clone, Debug)]
pub(crate) struct RecordRead {
    pub id: String,
    pub source: SourceId,
    /// The name of the form, as the questions to the records name it.
    pub form: String,
    /// The form with its version, as the page of the module is asked (`ai-settings@1.0.0`).
    versioned: String,
    pub fields: FieldCommands,
    row: Option<FormRow>,
    /// The revision of the record in this read (the `expect` of every write on it).
    pub revision: Option<RevisionToken>,
}

impl RecordRead {
    /// The first read of `id` for the form `declared`.
    ///
    /// # Errors
    /// The refusal of the module's page (`form-source-unknown` when the module has none for it or says "not there yet").
    pub(crate) fn first(
        records: &dyn Records,
        declared: &ModuleForm,
        source: SourceId,
        id: &str,
    ) -> Result<Self, Coded> {
        let bound: Vec<_> = declared
            .map
            .iter()
            .flat_map(|(_, values)| values.iter())
            .filter_map(|v| records.command_decl(source, v))
            .collect();
        let read = Self {
            id: id.to_owned(),
            source,
            form: declared.form.name.clone(),
            versioned: format!(
                "{}@{}.{}.0",
                declared.form.name, declared.form.major, declared.form.minor
            ),
            fields: FieldCommands::of(declared, &bound),
            row: None,
            revision: None,
        };
        read.again(records)
    }

    /// The same record read again (after a write, or a conflict): new values, new `may`, new revision; the pins of its rows are renewed.
    ///
    /// # Errors
    /// As [`RecordRead::first`].
    pub(crate) fn again(&self, records: &dyn Records) -> Result<Self, Coded> {
        let rows = records
            .page(FormAt::new(self.source, &self.versioned), &self.id)?
            .ok_or_else(|| Coded::new("form-source-unknown"))?;
        let at = FormAt::new(self.source, &self.form);
        let fresh = Self {
            row: rows.into_iter().find(|r| r.key == self.id),
            revision: records.revision(at, &self.id),
            ..self.clone()
        };
        fresh.pin(records);
        Ok(fresh)
    }

    /// Every editable row's command holds the revision of THIS read (the gate sends it as `expect`, never a newer one it read itself).
    fn pin(&self, records: &dyn Records) {
        let at = FormAt::new(self.source, &self.form);
        let Some(dialogs) = records.dialogs(at) else {
            return;
        };
        for command in self.rows().iter().filter_map(|r| r.command.as_deref()) {
            dialogs.open(
                &DialogKey::new(&self.form, command, &self.id),
                Pin::read(records, at, &self.id),
            );
        }
    }

    /// The rows, in the order of the map.
    pub(crate) fn rows(&self) -> Vec<PageRow> {
        let may = |command: &str| {
            self.row
                .as_ref()
                .is_some_and(|r| r.may.iter().any(|m| m == command))
        };
        self.fields
            .rows()
            .map(|(channel, field)| {
                let command = self
                    .fields
                    .command_for(field)
                    .filter(|c| may(c))
                    .map(str::to_owned);
                let value = self
                    .row
                    .as_ref()
                    .and_then(|r| r.field(channel, field).first().copied())
                    .unwrap_or_default();
                PageRow {
                    name: field.to_owned(),
                    label: TextId::new(field),
                    value: value.to_owned(),
                    editable: command.is_some(),
                    command,
                    refusal: None,
                }
            })
            .collect()
    }
}
