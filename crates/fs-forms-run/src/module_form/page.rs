//! The generic page of a module form, made in memory from the form the module serves: a title, the fields as rows (read only in
//! `Confirm`, editable in `Edit`, each by its own command in `Record`), a Confirm and a Cancel button. It holds word ids and values, no widget; the surface that draws it
//! says the words and uses the existing blocks. No module-specific code.
//!
//! Pattern: Value Object (the page as data); the drawing is the owner's, the rights stay in the write path of the session.

use super::mode::{FormMode, Served};
use super::record::RecordRead;
use fs_components_words::TextId;
use fs_kernel_interfaces::module::RevisionToken;

use crate::view::Coded;

/// One row of the page.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PageRow {
    /// The name of the field (the parameter of the command, or the channel of an existing row).
    pub name: String,
    /// The word id of its label (the module's word, or the name itself).
    pub label: TextId,
    /// What it holds now.
    pub value: String,
    /// The person may change it (`Edit`, and a `Record` row whose command the record lists in its `may`).
    pub editable: bool,
    /// The command that changes this row (`Record` only, when it is editable): the key of the contract.
    pub command: Option<String>,
    /// The refusal of the last confirm of THIS row (`Record` only).
    pub refusal: Option<Coded>,
}

/// The two buttons of the page; their words are host texts (`module-form-confirm`, `module-form-cancel`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PageButton {
    /// Runs the command of the form.
    Confirm,
    /// Closes the window without running anything.
    Cancel,
}

impl PageButton {
    /// The host word of the button.
    #[must_use]
    pub fn word(self) -> &'static str {
        match self {
            Self::Confirm => "module-form-confirm",
            Self::Cancel => "module-form-cancel",
        }
    }
}

/// The page of one module form window.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ModuleFormPage {
    /// The word id of the title (the label of the create command, else its key).
    pub title: TextId,
    /// What the form asks of the person.
    pub mode: FormMode,
    /// The rows, in order.
    pub rows: Vec<PageRow>,
    /// The refusal of the last confirm, shown in the window.
    pub notice: Option<Coded>,
    /// The revision of the record the rows were read at (`Record` only): the `expect` of every write on it.
    pub revision: Option<RevisionToken>,
    /// What the author of the form must see, told once when the form was loaded
    /// (`host-notice-module-form-field-ambiguous{form, field}`).
    pub notices: Vec<Coded>,
}

impl ModuleFormPage {
    pub(crate) fn of(served: &Served) -> Self {
        let rows = match served.mode {
            FormMode::Edit => served
                .params
                .iter()
                .map(|p| PageRow {
                    name: p.name.clone(),
                    label: TextId::new(p.label.clone().unwrap_or_else(|| p.name.clone())),
                    value: p.default.first().cloned().unwrap_or_default(),
                    editable: true,
                    command: None,
                    refusal: None,
                })
                .collect(),
            FormMode::Record => served
                .record
                .as_ref()
                .map(RecordRead::rows)
                .unwrap_or_default(),
            _ => served
                .existing
                .iter()
                .map(|(name, value)| PageRow {
                    name: name.clone(),
                    label: TextId::new(name.clone()),
                    value: value.clone(),
                    editable: false,
                    command: None,
                    refusal: None,
                })
                .collect(),
        };
        Self {
            title: TextId::new(served.title.clone()),
            mode: served.mode,
            rows,
            notice: None,
            revision: served.record.as_ref().and_then(|r| r.revision.clone()),
            notices: served.notices.clone(),
        }
    }

    /// The buttons: always Confirm, then Cancel.
    #[must_use]
    pub fn buttons(&self) -> [PageButton; 2] {
        [PageButton::Confirm, PageButton::Cancel]
    }
}
