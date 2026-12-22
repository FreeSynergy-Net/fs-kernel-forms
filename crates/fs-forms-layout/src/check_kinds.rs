//! The check of `[form-by-kind."<command>"]`: the rows say which module form a command opens for a record of a kind, so the command must
//! be one the description really runs (an `[[action]]` or a menu line), the kind word must not be empty, the form must look like
//! `name@H.N` and a kind may be named once per command. Offline: the shape only; the host parses the words (`FormRef`, `MarkKey`) and
//! asks the module whether it serves the form.
//!
//! Pattern: Specification (one pure rule set over the rows and the commands of the description); only appends problems.

use std::collections::HashSet;

use crate::codes::LayoutCode;
use crate::doc::{Item, LayoutDoc, MenuDoc};
use crate::doc_words::ActionTarget;
use fs_kernel_types::coded::Coded;

type Problems = Vec<Coded<LayoutCode>>;

fn bad(command: &str, mark: &str, cause: &str) -> Coded<LayoutCode> {
    Coded::new(LayoutCode::FormByKindInvalid)
        .with_text("command", command.to_string())
        .with_text("mark", mark.to_string())
        .with_text("cause", cause.to_string())
}

/// The commands of the menu lines, children too.
fn menu_commands<'a>(list: &'a [Item<MenuDoc>], out: &mut HashSet<&'a str>) {
    for m in list {
        if let Some((_, command)) = &m.v.command {
            out.insert(command);
        }
        menu_commands(&m.v.children, out);
    }
}

/// `name@H.N` or `name@H.N.P`, the name one word (no space, no `@`, no `/`).
fn form_shaped(text: &str) -> bool {
    let Some((name, version)) = text.rsplit_once('@') else {
        return false;
    };
    let word = !name.is_empty() && !name.contains(|c: char| c.is_whitespace() || c == '/');
    let parts: Vec<&str> = version.split('.').collect();
    let numbers = parts
        .iter()
        .all(|p| !p.is_empty() && p.bytes().all(|b| b.is_ascii_digit()));
    word && numbers && (2..=3).contains(&parts.len())
}

/// Runs the rule on every row; only appends problems.
pub(crate) fn check_form_by_kind(doc: &LayoutDoc, out: &mut Problems) {
    if doc.form_by_kind.is_empty() {
        return;
    }
    let mut run: HashSet<&str> = doc
        .actions
        .iter()
        .filter_map(|a| match &a.v.target {
            ActionTarget::Command { command, .. } => Some(command.as_str()),
            _ => None,
        })
        .collect();
    menu_commands(&doc.menu, &mut run);
    let mut seen: HashSet<(&str, &str)> = HashSet::new();
    for row in &doc.form_by_kind {
        let (command, mark) = (row.command.as_str(), row.mark.as_str());
        if !run.contains(command) {
            out.push(bad(command, mark, "command-unknown"));
        }
        if mark.trim().is_empty() {
            out.push(bad(command, mark, "mark-empty"));
        }
        if !form_shaped(&row.form) {
            out.push(bad(command, mark, "form-invalid"));
        }
        if !seen.insert((command, mark)) {
            out.push(bad(command, mark, "row-twice"));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::form_shaped;

    #[test]
    fn a_form_is_a_word_and_a_version() {
        assert!(form_shaped("ai-settings@1.0"));
        assert!(form_shaped("me@1.2.3"));
        for bad in [
            "me",
            "me@1",
            "@1.0",
            "me@a.b",
            "m e@1.0",
            "me@1.0.0.0",
            "me@1.",
        ] {
            assert!(!form_shaped(bad), "{bad}");
        }
    }
}
