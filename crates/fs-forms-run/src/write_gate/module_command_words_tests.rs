//! Tests: the word of a command, asked in order: the message of the description, the module's own `<module>.cmd.<name>`, the declared
//! label, the raw command.
//!
//! Pattern: none (tests).

use std::sync::Arc;

use fs_components_core::form_write::FormWrite;

use super::WriteGate;
use super::contract_tests::{cmd, gate_of};
use super::fire_tests::{PLACE, action};

/// A gate for `command` whose module words are `known` (a key not in it comes back as itself, as every words source does).
fn gate_with(command: &str, label: Option<&str>, known: &'static [(&str, &str)]) -> WriteGate {
    let mut decl = cmd(command, vec![]);
    decl.label = label.map(str::to_owned);
    let (g, _) = gate_of(vec![decl], &[], "menu", command);
    WriteGate {
        say: Arc::new(move |k: &str| {
            known
                .iter()
                .find(|(key, _)| *key == k)
                .map_or_else(|| k.to_owned(), |(_, t)| (*t).to_owned())
        }),
        ..g
    }
}

#[test]
fn the_module_key_is_found_when_the_description_has_no_word() {
    let g = gate_with(
        "files.folder.create",
        None,
        &[("files.cmd.folder-create", "New folder")],
    );
    assert_eq!(g.menu_lines(None)[0].label, "New folder");
}

#[test]
fn a_word_of_the_description_wins_over_the_module_key() {
    let g = gate_with(
        "files.folder.create",
        None,
        &[("files.cmd.folder-create", "New folder")],
    );
    let mut a = action(Some(PLACE), "menu", "files.folder.create");
    a.label = "Ordner anlegen".into();
    let g = WriteGate {
        actions: Arc::new(vec![a]),
        ..g
    };
    assert_eq!(g.menu_lines(None)[0].label, "Ordner anlegen");
}

#[test]
fn the_old_order_is_unchanged_without_a_module_word() {
    // the declared label still answers, then the raw command
    let g = gate_with("group.create", Some("x.label"), &[("x.label", "Declared")]);
    assert_eq!(g.menu_lines(None)[0].label, "Declared");
    let g = gate_with("group.create", None, &[]);
    assert_eq!(g.menu_lines(None)[0].label, "group.create");
}

#[test]
fn a_command_without_a_module_part_does_not_panic_and_stays_raw() {
    // no declaration and no module part: nothing is guessed, the raw command is shown as before
    let g = gate_with("x.edit", None, &[]);
    for c in ["create", ".x", ""] {
        assert_eq!(g.word_of(&action(Some(PLACE), "menu", c), None), c);
    }
}
