//! The word key of a command: the one rule "command -> key of its words".
//!
//! Pattern: none (a pure function; nearest: Value Object) – the key is a small value derived from the command, in ONE place, so
//! every reader (menus, actions, the write gate, the tests) names the words the same way.
//! (Deviation: a plain function, not a type; there is nothing to hold, only a rule.)

/// The key of the words of a command: the dots become dashes (`board.create` -> `board-create`).
#[must_use]
pub fn word_key(command: &str) -> String {
    command.replace('.', "-")
}

/// The key under which the MODULE of a command ships its word: the first part of the command id is the module, the rest follows with
/// dashes (`files.folder.create` -> `files.cmd.folder-create`, `group.member.add` -> `group.cmd.member-add`, `person.update` ->
/// `person.cmd.update`). `None` for an id with no module part (no dot, or an empty side), so nothing is guessed.
#[must_use]
pub fn module_word_key(command: &str) -> Option<String> {
    let (module, rest) = command.split_once('.')?;
    if module.is_empty() || rest.is_empty() {
        return None;
    }
    Some(format!("{module}.cmd.{}", word_key(rest)))
}

#[cfg(test)]
mod tests {
    use super::{module_word_key, word_key};

    #[test]
    fn the_module_key_of_real_commands() {
        // evidence: the `label` of each capability in the commands.json of the modules (files: `<type>.cmd.<command>`, texts of the module)
        assert_eq!(
            module_word_key("files.folder.create").as_deref(),
            Some("files.cmd.folder-create")
        );
        assert_eq!(
            module_word_key("group.create").as_deref(),
            Some("group.cmd.create")
        );
        assert_eq!(
            module_word_key("group.member.add").as_deref(),
            Some("group.cmd.member-add")
        );
        assert_eq!(
            module_word_key("person.profile.create").as_deref(),
            Some("person.cmd.profile-create")
        );
        assert_eq!(
            module_word_key("person.update").as_deref(),
            Some("person.cmd.update")
        );
    }

    #[test]
    fn a_command_without_a_module_part_has_no_module_key() {
        for c in ["", "create", ".create", "files.", "."] {
            assert_eq!(module_word_key(c), None, "{c:?}");
        }
    }

    #[test]
    fn the_dots_become_dashes() {
        assert_eq!(word_key("board.create"), "board-create");
        assert_eq!(word_key("a.b.c"), "a-b-c");
    }

    #[test]
    fn a_command_without_a_dot_stays_and_nothing_is_added() {
        assert_eq!(word_key("create"), "create");
        assert_eq!(word_key(""), "");
    }
}
