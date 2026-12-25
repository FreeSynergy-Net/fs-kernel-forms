//! The section `[form-by-kind."<command>"]` of a description or a fill.
//!
//! Pattern: Adapter (tree to model), part of the reading of `read.rs`.

use fs_forms_layout::KindForm;

use crate::fields::{Ctx, Fields};
use crate::keys::doc;
use crate::tree::Tree;

/// The section `[form-by-kind."<command>"]`: per command a table of kind word = module form text, as one row each.
pub(crate) fn form_by_kind(f: &mut Fields<'_>, cx: &mut Ctx<'_>) -> Vec<KindForm> {
    let mut rows = Vec::new();
    let Some(Tree::Obj(commands, line)) = f.raw_table(cx, doc::FORM_BY_KIND) else {
        return rows;
    };
    for (command, table) in commands {
        let Tree::Obj(kinds, _) = table else {
            cx.bad_at(*line, "type", command);
            continue;
        };
        for (mark, form) in kinds {
            if let Tree::Str(form) = form {
                rows.push(KindForm {
                    command: command.clone(),
                    mark: mark.clone(),
                    form: form.clone(),
                });
            } else {
                cx.bad_at(*line, "type", mark);
            }
        }
    }
    rows
}
