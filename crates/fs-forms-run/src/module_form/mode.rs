//! What a served form is, read from the form itself: its create command and the fields of that command. A form whose create command
//! has no fields is confirm-only (the person only says yes); with fields it is an editable page. The caller chooses nothing.
//!
//! Pattern: Specification – the one predicate "confirm-only or fields" over what the module declares; the caller never says the mode.

use fs_forms_bind::FormRef;

use super::{MODULE_FORM_NO_COMMAND, MODULE_FORM_NOT_SERVED};
use crate::command_params::Param;
use crate::form_at::{FormAt, SourceId};
use crate::form_data::FormData;
use crate::records::Records;
use crate::view::Coded;

/// What a module form window asks of the person.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum FormMode {
    /// The create command has no fields: the person confirms or cancels.
    Confirm,
    /// The create command has fields: the person fills them in, then confirms.
    Edit,
}

/// The served form with what the page needs of it.
pub(crate) struct Served {
    /// The name of the form, as the questions to the records name it.
    pub form: String,
    pub source: SourceId,
    /// The key of the create command of the form (`me.create`).
    pub command: String,
    pub params: Vec<Param>,
    pub title: String,
    pub mode: FormMode,
    /// What the form holds already, read only: `(channel, value)` of its rows.
    pub existing: Vec<(String, String)>,
}

/// The channel of the form that creates something.
const CREATE: &str = "create";

fn existing(data: &FormData) -> Vec<(String, String)> {
    data.rows
        .iter()
        .flat_map(|r| {
            r.values
                .iter()
                .filter_map(|(c, _)| r.get(c).map(|v| (c.clone(), v.to_owned())))
        })
        .collect()
}

/// The form `form` as the records serve it.
///
/// # Errors
/// `host-notice-module-form-not-served{form, version}`; `host-notice-module-form-no-command{form}` (the form binds no create command).
pub(crate) fn served(records: &dyn Records, form: &FormRef) -> Result<Served, Coded> {
    // the questions to the records name a form by its name; the version the module declares is compared here
    let forms: Vec<FormData> = records
        .forms()
        .iter()
        .filter(|d| d.declared.form == *form)
        .cloned()
        .collect();
    let data = FormData::at(&forms, FormAt::unsaid(&form.name)).ok_or_else(|| {
        Coded::new(MODULE_FORM_NOT_SERVED)
            .with("form", form.name.clone())
            .with("version", format!("{}.{}", form.major, form.minor))
    })?;
    let command = data
        .command_key(CREATE)
        .ok_or_else(|| Coded::new(MODULE_FORM_NO_COMMAND).with("form", form.name.clone()))?
        .to_owned();
    let source = SourceId::from_layout(data.source);
    let params = records.command_params(source, &command);
    let title = records
        .command_decl(source, &command)
        .and_then(|d| d.label)
        .unwrap_or_else(|| command.clone());
    let mode = if params.is_empty() {
        FormMode::Confirm
    } else {
        FormMode::Edit
    };
    Ok(Served {
        form: form.name.clone(),
        source,
        command,
        params,
        title,
        mode,
        existing: existing(data),
    })
}
