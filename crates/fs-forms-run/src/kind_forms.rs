//! The table `[form-by-kind."<command>"]` of a description as the host reads it: for a record of a KIND (the word in its channel `mark`:
//! `core.ai`) a command opens the module form named in the row instead of its own dialog. The table is data of the description: no
//! kind is known here, a new kind is a new row. The module form is served by the module of the records the command is about.
//!
//! Pattern: First-Class Collection (the rows) with a lookup; parse, don't validate (mark and form are parsed once, a bad row is a notice
//! and the row is left out, so the normal dialog stays).

use fs_forms_bind::FormRef;
use fs_forms_layout::Layout;
use fs_kernel_interfaces::forms::MarkKey;
use fs_kernel_types::CheckedName as _;

use crate::view::Coded;

/// One row: the command, the kind it is for, the form it opens.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Row {
    command: String,
    mark: MarkKey,
    form: FormRef,
}

/// The rows of `[form-by-kind]`; empty = every command runs its own way.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct KindForms(Vec<Row>);

impl KindForms {
    /// The rows of `layout`; a row whose kind word or form text does not parse is `form-by-kind-row-invalid{command, mark}` in `notices`
    /// and is left out.
    pub(crate) fn of(layout: &Layout, notices: &mut Vec<Coded>) -> Self {
        let mut rows = Vec::new();
        for r in &layout.doc().form_by_kind {
            match (MarkKey::parse(&r.mark), FormRef::parse(&r.form)) {
                (Ok(mark), Ok(form)) => rows.push(Row {
                    command: r.command.clone(),
                    mark,
                    form,
                }),
                _ => notices.push(
                    Coded::new("form-by-kind-row-invalid")
                        .with("command", &r.command)
                        .with("mark", &r.mark),
                ),
            }
        }
        Self(rows)
    }

    /// The notices of the rows that do not parse (the window says them once).
    pub(crate) fn problems(layout: &Layout) -> Vec<Coded> {
        let mut notices = Vec::new();
        Self::of(layout, &mut notices);
        notices
    }

    /// Rows made by hand (tests of the gate and the records).
    #[cfg(test)]
    pub(crate) fn of_rows(rows: &[(&str, MarkKey, FormRef)]) -> Self {
        Self(
            rows.iter()
                .map(|(command, mark, form)| Row {
                    command: (*command).to_owned(),
                    mark: mark.clone(),
                    form: form.clone(),
                })
                .collect(),
        )
    }

    /// The form `command` opens for a record of the kind `mark`; `None` = the command runs its own way for it.
    #[must_use]
    pub fn form_for(&self, command: &str, mark: &MarkKey) -> Option<&FormRef> {
        self.0
            .iter()
            .find(|r| r.command == command && r.mark == *mark)
            .map(|r| &r.form)
    }

    /// Whether any row is named for `command`.
    #[must_use]
    pub fn names(&self, command: &str) -> bool {
        self.0.iter().any(|r| r.command == command)
    }

    /// No row at all.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}

#[cfg(test)]
mod tests;
