//! The generic page of a module form, made in memory from the form the module serves: a title, the fields as rows (read only in
//! `Confirm`, editable in `Edit`), a Confirm and a Cancel button. It holds word ids and values, no widget; the surface that draws it
//! says the words and uses the existing blocks. No module-specific code.
//!
//! Pattern: Value Object (the page as data); the drawing is the owner's, the rights stay in the write path of the session.

use super::mode::{FormMode, Served};
use crate::view::Coded;

/// One row of the page.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PageRow {
    /// The name of the field (the parameter of the command, or the channel of an existing row).
    pub name: String,
    /// The word id of its label (the module's word, or the name itself).
    pub label: String,
    /// What it holds now.
    pub value: String,
    /// The person may change it (`Edit` only).
    pub editable: bool,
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
    pub title: String,
    /// What the form asks of the person.
    pub mode: FormMode,
    /// The rows, in order.
    pub rows: Vec<PageRow>,
    /// The refusal of the last confirm, shown in the window.
    pub notice: Option<Coded>,
}

impl ModuleFormPage {
    pub(crate) fn of(served: &Served) -> Self {
        let rows = match served.mode {
            FormMode::Edit => served
                .params
                .iter()
                .map(|p| PageRow {
                    name: p.name.clone(),
                    label: p.label.clone().unwrap_or_else(|| p.name.clone()),
                    value: p.default.first().cloned().unwrap_or_default(),
                    editable: true,
                })
                .collect(),
            _ => served
                .existing
                .iter()
                .map(|(name, value)| PageRow {
                    name: name.clone(),
                    label: name.clone(),
                    value: value.clone(),
                    editable: false,
                })
                .collect(),
        };
        Self {
            title: served.title.clone(),
            mode: served.mode,
            rows,
            notice: None,
        }
    }

    /// The buttons: always Confirm, then Cancel.
    #[must_use]
    pub fn buttons(&self) -> [PageButton; 2] {
        [PageButton::Confirm, PageButton::Cancel]
    }
}
