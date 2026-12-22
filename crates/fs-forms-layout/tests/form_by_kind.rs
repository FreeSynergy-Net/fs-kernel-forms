//! The check of `[form-by-kind]` rows (`check_kinds`): a command must be run by an action or a menu line (children too), the kind word
//! must not be blank, a kind is named once per command and the form must look like `name@H.N`.
//!
//! Pattern: none (tests).
#![allow(clippy::assert_is_empty)] // tests: plain asserts read best
mod support;

use fs_forms_layout::*;
use support::ParamText as _;
use support::*;

fn menu(kind: MenuKind, command: Option<&str>, children: Vec<Item<MenuDoc>>) -> MenuDoc {
    MenuDoc {
        kind,
        label_key: None,
        command: command.map(|c| (1, c.to_owned())),
        on: None,
        shortcut: None,
        view: None,
        children,
    }
}
fn action(command: &str) -> Item<ActionDoc> {
    bare(ActionDoc {
        trigger: Trigger::Button,
        at: None,
        target: ActionTarget::Command {
            source: 1,
            command: command.into(),
        },
        confirm: None,
    })
}
fn row(command: &str, mark: &str, form: &str) -> KindForm {
    KindForm {
        command: command.into(),
        mark: mark.into(),
        form: form.into(),
    }
}
/// A description that runs `person.edit` by an action and `person.top` by a menu line and `person.drop` by a menu line that is a child of a menu.
fn base(rows: Vec<KindForm>) -> LayoutDoc {
    let mut d = doc("board");
    d.sources = vec![item(
        "source:1",
        SourceDoc {
            range: "tasks@>=0.1, <0.2".into(),
            data_type: "T".into(),
            scope: None,
        },
    )];
    d.actions = vec![action("person.edit")];
    let line = item(
        "menu:0.0",
        menu(MenuKind::Command, Some("person.drop"), vec![]),
    );
    let top = item(
        "menu:1",
        menu(MenuKind::Command, Some("person.top"), vec![]),
    );
    d.menu = vec![item("menu:0", menu(MenuKind::Menu, None, vec![line])), top];
    d.form_by_kind = rows;
    d
}
fn causes(rows: Vec<KindForm>) -> Vec<String> {
    base(rows)
        .check(&OpenCatalog, &Limits::declared())
        .err()
        .unwrap_or_default()
        .iter()
        .filter(|c| c.code() == LayoutCode::FormByKindInvalid)
        .filter_map(|c| c.param_text("cause").map(str::to_owned))
        .collect()
}

#[test]
fn rows_for_an_action_and_for_a_child_menu_line_are_accepted() {
    let rows = vec![
        row("person.edit", "core.ai", "ai-settings@1.0"),
        row("person.drop", "core.ai", "ai-settings@1.0"),
        row("person.top", "core.ai", "ai-settings@1.0"),
    ];
    assert_eq!(causes(rows), Vec::<String>::new());
}

#[test]
fn a_command_nobody_runs_is_refused() {
    assert_eq!(
        causes(vec![row("person.nobody", "core.ai", "ai-settings@1.0")]),
        ["command-unknown"]
    );
}

#[test]
fn a_blank_kind_word_is_refused_and_the_words_are_not_trimmed_otherwise() {
    for blank in ["", "  ", "\t"] {
        assert_eq!(
            causes(vec![row("person.edit", blank, "ai-settings@1.0")]),
            ["mark-empty"],
            "{blank:?}"
        );
    }
    // the check looks at blankness only: the spaces round a word are left to the host that parses the word
    assert_eq!(
        causes(vec![row("person.edit", " core.ai ", "ai-settings@1.0")]),
        Vec::<String>::new()
    );
}

#[test]
fn the_same_kind_twice_for_one_command_is_refused() {
    let rows = vec![
        row("person.edit", "core.ai", "ai-settings@1.0"),
        row("person.edit", "core.ai", "other@1.0"),
    ];
    assert_eq!(causes(rows), ["row-twice"]);
    // another kind, or the same kind on another command, is fine
    let rows = vec![
        row("person.edit", "core.ai", "ai-settings@1.0"),
        row("person.edit", "core.bot", "ai-settings@1.0"),
        row("person.drop", "core.ai", "ai-settings@1.0"),
    ];
    assert_eq!(causes(rows), Vec::<String>::new());
}

#[test]
fn a_slash_or_a_blank_in_the_form_name_is_refused() {
    for form in ["a/b@1.0", "a b@1.0", "ai-settings", "ai-settings@1"] {
        assert_eq!(
            causes(vec![row("person.edit", "core.ai", form)]),
            ["form-invalid"],
            "{form}"
        );
    }
}
