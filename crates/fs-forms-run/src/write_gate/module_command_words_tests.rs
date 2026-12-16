//! Tests: the word of a command: the message of the description, else the declared label (a word id of the declaring module, asked
//! through `say`), else the raw command.
//!
//! Pattern: none (tests).

use std::sync::Arc;

use fs_components_core::form_write::FormWrite;

use super::WriteGate;
use super::contract_tests::{cmd, gate_of};
use super::fire_tests::{PLACE, action};

/// A gate for `command` declared with `label`, whose words are `known` (an unknown key comes back as itself, like every words source).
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

const WORDS: &[(&str, &str)] = &[
    ("person.cmd.me-create", "Create me"),
    ("board.cmd.board-create", "New board"),
    ("board.cmd.column-create", "New column"),
];

#[test]
fn the_declared_label_is_asked_through_say_whatever_the_command_id_looks_like() {
    for (command, label, word) in [
        ("me.create", "person.cmd.me-create", "Create me"),
        ("board.create", "board.cmd.board-create", "New board"),
        ("column.create", "board.cmd.column-create", "New column"),
    ] {
        let g = gate_with(command, Some(label), WORDS);
        assert_eq!(g.menu_lines(None)[0].label, word, "{command}");
    }
}

#[test]
fn a_word_of_the_description_wins_over_the_declared_label() {
    let g = gate_with("me.create", Some("person.cmd.me-create"), WORDS);
    let mut a = action(Some(PLACE), "menu", "me.create");
    a.label = "Mich anlegen".into();
    let g = WriteGate {
        actions: Arc::new(vec![a]),
        ..g
    };
    assert_eq!(g.menu_lines(None)[0].label, "Mich anlegen");
}

#[test]
fn a_command_without_a_declared_label_or_a_declaration_stays_raw_and_does_not_panic() {
    let g = gate_with("group.create", None, WORDS);
    assert_eq!(g.menu_lines(None)[0].label, "group.create");
    for c in ["create", ".x", ""] {
        assert_eq!(g.word_of(&action(Some(PLACE), "menu", c), None), c);
    }
}
