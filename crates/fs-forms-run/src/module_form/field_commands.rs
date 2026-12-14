//! Which command changes which field of a record form (`ai-settings@1.0`): built ONCE from the declared form and the commands its map
//! binds, then asked "the command of this field" (an answer or none). No table of field names in code: the map says which fields the
//! form shows, the declarations say which command sets exactly one of them.
//!
//! Rule: for every field of the map (the map VALUE, never the channel name) exactly ONE bound command that writes (`access = write`),
//! updates (`activity = Update`) and has exactly ONE parameter whose name is that field makes the field editable through it. None, or
//! more than one, leaves the field read only; more than one is also an ambiguity the author of the form must see (reported once).
//! A command with more parameters, or one that creates or deletes, never counts.
//!
//! Pattern: Specification (the predicate "this command is THE setter of this field") held as a Value Object built by parsing.

use fs_forms_bind::ModuleForm;

use crate::command_params::{Access, DeclaredCommand};

/// The activity word of a command that changes a record.
const UPDATE: &str = "Update";

/// One field of the form, with what changes it.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Setter {
    /// The channel of the map that points at the field (its row label).
    channel: String,
    /// The field of the record.
    field: String,
    /// The commands that qualify for the field, in the order of the map.
    candidates: Vec<String>,
}

/// The fields of a record form and the command of each.
///
/// Pattern: Specification as Value Object – parsed once from the declaration, then only asked.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct FieldCommands {
    setters: Vec<Setter>,
}

/// Whether `command` is a setter of exactly `field`: writes, updates, one parameter named as the field.
fn sets(command: &DeclaredCommand, field: &str) -> bool {
    command.access == Some(Access::Write)
        && command.activity.as_deref() == Some(UPDATE)
        && matches!(command.params.as_slice(), [only] if only.name == field)
}

impl FieldCommands {
    /// Parses the form: `bound` are the declarations of the commands the map of `form` binds (its values that are command keys).
    /// Every map value that is a field of the form is a row, in the order of the map.
    pub(crate) fn of(form: &ModuleForm, bound: &[DeclaredCommand]) -> Self {
        let mut setters: Vec<Setter> = Vec::new();
        for (channel, values) in &form.map {
            for field in values
                .iter()
                .filter(|v| form.fields.iter().any(|(f, _)| f == *v))
            {
                if setters.iter().any(|s| s.field == *field) {
                    continue;
                }
                let candidates = bound
                    .iter()
                    .filter(|c| sets(c, field))
                    .map(|c| c.key.to_string())
                    .collect();
                setters.push(Setter {
                    channel: channel.clone(),
                    field: field.clone(),
                    candidates,
                });
            }
        }
        Self { setters }
    }

    /// The command that changes `field`; `None` = it is read only (no setter, or more than one).
    pub(crate) fn command_for(&self, field: &str) -> Option<&str> {
        self.setters
            .iter()
            .find(|s| s.field == field)
            .and_then(|s| match s.candidates.as_slice() {
                [only] => Some(only.as_str()),
                _ => None,
            })
    }

    /// The rows of the form as `(label channel, field)`, in order.
    pub(crate) fn rows(&self) -> impl Iterator<Item = (&str, &str)> {
        self.setters
            .iter()
            .map(|s| (s.channel.as_str(), s.field.as_str()))
    }

    /// The fields that more than one command claims (the author of the form must decide), in order.
    pub(crate) fn ambiguous(&self) -> impl Iterator<Item = &str> {
        self.setters
            .iter()
            .filter(|s| s.candidates.len() > 1)
            .map(|s| s.field.as_str())
    }
}
