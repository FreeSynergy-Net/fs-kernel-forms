//! What the `writes` column of a form says about its commands: the one place that reads it, and the module's [`Declaration`] made
//! from it.
//!
//! Pattern: Interpreter of the declaration (no `match` on a command name: the shape of `writes` decides) + Value object.

use fs_kernel_interfaces::forms::{Art, Channel, Form};
use fs_kernel_interfaces::module::{CommandFacts, Declaration};
use fs_kernel_interfaces::object::{CommandKey, KindKey, KindName};
use fs_kernel_types::CheckedName as _;

use crate::error::{Failure, SampleCode, fail};
use crate::project::{Table, data_channels};

/// How a command runs, read from its declaration.
#[derive(Debug, PartialEq, Eq)]
pub enum Shape {
    /// No `writes` column: the declaration does not say what it writes.
    Unknown,
    /// An empty `writes` column (`open` and `remove` look the same): nothing to write.
    Nothing,
    /// It writes these channels and makes a record: they cover every required data channel of the form.
    Creates(Vec<(String, bool)>),
    /// It writes these channels of an existing record.
    Changes(Vec<(String, bool)>),
}

/// The command channel `name` of a form. A bare channel (`create`) is declared as `kind.create` (see [`declaration`]): the word after
/// the last `.` is tried when the whole name is no channel.
#[must_use]
pub fn command<'a>(form: &'a Form, name: &str) -> Option<&'a Channel> {
    form.channel(name)
        .or_else(|| {
            name.rsplit_once('.')
                .and_then(|(_, bare)| form.channel(bare))
        })
        .filter(|c| c.arts.first() == Some(&Art::Command))
}

/// The shape of a command channel.
#[must_use]
pub fn shape(form: &Form, channel: &Channel) -> Shape {
    match channel.writes.as_deref() {
        None => Shape::Unknown,
        Some([]) => Shape::Nothing,
        Some(list) => {
            let writes: Vec<(String, bool)> = list
                .iter()
                .map(|w| (w.channel.clone(), w.required))
                .collect();
            let needed: Vec<&str> = data_channels(form)
                .into_iter()
                .filter(|n| form.channel(n).is_some_and(|c| c.required))
                .collect();
            let covers =
                !needed.is_empty() && needed.iter().all(|n| writes.iter().any(|w| w.0 == *n));
            if covers {
                Shape::Creates(writes)
            } else {
                Shape::Changes(writes)
            }
        }
    }
}

/// The commands (as the keys the module declares, `task.move`) a person may be offered on a record (`changes`) or on the set (`creates`):
/// only those that have an effect here, and those whose effect the form does not say (offered on both).
///
/// # Errors
/// `key-bad` when a command channel of the form is no command key.
pub fn offered(form: &Form, kind: &str) -> Result<(Vec<String>, Vec<String>), Failure> {
    let kind = if kind.is_empty() { &form.name } else { kind };
    let key = |c: &fs_kernel_interfaces::forms::Channel| {
        command_key_of(kind, &c.name).map(|k| k.to_string())
    };
    let (mut on_record, mut on_set) = (Vec::new(), Vec::new());
    for c in form
        .channels
        .iter()
        .filter(|c| c.arts.first() == Some(&Art::Command))
    {
        match shape(form, c) {
            Shape::Changes(_) => on_record.push(key(c)?),
            Shape::Creates(_) => on_set.push(key(c)?),
            // The form does not say where it works: it is offered where a person can ask (the module decides when it is applied);
            // a command that is declared as writing nothing (`remove`) stays unoffered.
            Shape::Unknown => {
                let key = key(c)?;
                on_record.push(key.clone());
                on_set.push(key);
            }
            Shape::Nothing => {}
        }
    }
    Ok((on_record, on_set))
}

/// The key a command channel is declared under: the channel itself when it is a command key (`card.move`), else `<kind>.<channel>` with
/// the kind in lower case (`Task` -> `task.create`): a command key has no upper case and needs a dot.
///
/// # Errors
/// `key-bad` (`what` = the channel) when the name makes no command key: a fault of the sample description, told and not a panic.
pub fn command_key_of(kind_word: &str, channel: &str) -> Result<CommandKey, Failure> {
    CommandKey::parse(channel)
        .or_else(|_| {
            KindKey::parse(&kind_word.to_ascii_lowercase())
                .and_then(|kind| CommandKey::of(&kind, channel))
        })
        .map_err(|_| fail(SampleCode::KeyBad, "what", channel))
}

/// What the module declares (`ModuleRead::declared`): EVERY command channel of its forms, also one without an effect here, so that
/// its refusal stays the module's `unsupported` and not the wrapper's `unknown-command`. A key that two forms have is declared
/// once, by the first table. No command is for people only (a form does not say that) and none is a read word.
///
/// # Errors
/// `key-bad` when a command channel is no command key, a table kind is no kind name, or the declared keys do not make a declaration.
pub fn declaration(tables: &[Table]) -> Result<Declaration, Failure> {
    let mut facts: Vec<CommandFacts> = Vec::new();
    for table in tables {
        for channel in &table.form.channels {
            if channel.arts.first() != Some(&Art::Command) {
                continue;
            }
            let kind_word = if table.kind.is_empty() {
                &table.key
            } else {
                &table.kind
            };
            let key = command_key_of(kind_word, &channel.name)?;
            if facts.iter().any(|f| f.key == key) {
                continue;
            }
            let activity = match shape(&table.form, channel) {
                Shape::Creates(_) => "Create",
                Shape::Changes(_) => "Update",
                // The form does not say what happens: the AS2 base type.
                Shape::Unknown | Shape::Nothing => "Activity",
            };
            // A set without a data type names its form instead.
            let kind = if table.kind.is_empty() {
                &table.key
            } else {
                &table.kind
            };
            let kind = KindName::parse(kind)
                .map_err(|_| fail(SampleCode::KeyBad, "what", kind.as_str()))?;
            facts.push(CommandFacts::new(key, kind, activity));
        }
    }
    Declaration::of(facts).map_err(|_| fail(SampleCode::KeyBad, "what", "declaration"))
}

#[cfg(test)]
mod tests {
    use fs_kernel_interfaces::forms::Art;

    use super::{command_key_of, offered};

    #[test]
    fn a_declared_command_without_a_writes_column_is_offered_by_its_key() {
        // a form of the catalog with a command channel whose `writes` column is missing (the form does not say what it writes)
        let (form, channel) = fs_kernel_interfaces::forms::catalog()
            .iter()
            .find_map(|f| {
                f.channels
                    .iter()
                    .find(|c| c.arts.first() == Some(&Art::Command) && c.writes.is_none())
                    .map(|c| (f, c))
            })
            .expect("a form with a command without a writes column");
        let (on_record, _) = offered(form, "Task").expect("a catalog form declares");
        let key = command_key_of("Task", &channel.name)
            .expect("a catalog channel is a key")
            .to_string();
        assert!(
            on_record.contains(&key),
            "offered on a record: {on_record:?}"
        );
    }
}
