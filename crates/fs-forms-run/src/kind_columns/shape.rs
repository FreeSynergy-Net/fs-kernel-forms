//! Which commands the decorator changes: the three shapes of a command on the records of a run-time kind, read from the declaration
//! alone (no command name is known here).
//!
//! Pattern: Specification (the predicate "this command is of that shape") as a Value Object built by parsing the declaration.

use crate::command_params::{DeclaredCommand, Param};

/// The end of a template parameter's name.
pub(super) const TEMPLATE: &str = ".<field>";
/// The parameter that names the kind (the scope of the source), and the pair of a setter of one field.
pub(super) const KIND: &str = "kind";
const FIELD: &str = "field";
const VALUE: &str = "value";
/// The prefix of the input of a column in the dialog and in the call.
pub(super) const VALUE_PREFIX: &str = "value.";

/// What a command does to the records of a kind.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Shape {
    /// `value.<field>`: makes a record from one value per column.
    Template,
    /// `field` and `value`: sets one column; the dialog offers every column, each changed one is one call.
    Setter,
    /// `kind` and a record in `one_of`: works on the chosen record, the kind is the source's.
    OnRecord,
}

impl Shape {
    /// The shape of the command, `None` = not about the records of a kind.
    pub(super) fn of(decl: Option<&DeclaredCommand>, params: &[Param]) -> Option<Self> {
        let has = |name: &str| params.iter().any(|p| p.name == name);
        if params.iter().any(|p| p.name.ends_with(TEMPLATE)) {
            Some(Self::Template)
        } else if has(FIELD) && has(VALUE) {
            Some(Self::Setter)
        } else if has(KIND)
            && decl.is_some_and(|d| d.one_of.iter().any(|l| l.iter().any(|n| n == "record")))
        {
            Some(Self::OnRecord)
        } else {
            None
        }
    }

    /// Whether the dialog needs the columns of the kind.
    pub(super) fn wants_columns(self) -> bool {
        self != Self::OnRecord
    }

    /// `params` as the dialog asks them: no `kind`; a template or a setter gives one input per column.
    pub(super) fn asked(self, params: &[Param], columns: &[String]) -> Vec<Param> {
        let mut out = Vec::new();
        for p in params.iter().filter(|p| p.name != KIND) {
            let template = p.name.ends_with(TEMPLATE);
            let setter = self == Self::Setter && (p.name == FIELD || p.name == VALUE);
            if !template && !setter {
                out.push(p.clone());
            } else if template || p.name == VALUE {
                let prefix = p
                    .name
                    .strip_suffix(TEMPLATE)
                    .map_or(VALUE_PREFIX.to_owned(), |x| format!("{x}."));
                for column in columns {
                    let mut one = p.clone();
                    one.name = format!("{prefix}{column}");
                    one.label = Some(format!("field.{column}"));
                    one.hint = None;
                    one.required = false;
                    one.field = (self == Self::Setter).then(|| column.clone());
                    out.push(one);
                }
            }
        }
        out
    }
}
