//! V8: a description that names a vault word (`introduce`, `lease`, `show-once`) is refused at check; near words pass.
//!
//! Pattern: none (tests).
mod support;

use fs_forms_layout::*;
use fs_kernel_types::{BasicValue, Reference};
use support::ParamText as _;
use support::*;

fn menu_line(command: &str) -> Item<MenuDoc> {
    item(
        "menu:0",
        MenuDoc {
            kind: MenuKind::Command,
            label_key: None,
            command: Some((1, command.to_owned())),
            on: None,
            shortcut: None,
            view: None,
            children: vec![],
        },
    )
}

fn with_menu(command: &str) -> LayoutDoc {
    let mut d = doc("board");
    d.menu = vec![menu_line(command)];
    d
}

/// The (elem, word) of every refusal of the code.
fn refused(d: LayoutDoc) -> Vec<(String, String)> {
    d.check(&OpenCatalog, &Limits::declared())
        .err()
        .unwrap_or_default()
        .iter()
        .filter(|c| c.code() == LayoutCode::VaultWordForbidden)
        .map(|c| {
            (
                c.param_text("elem").unwrap().to_owned(),
                c.param_text("word").unwrap().to_owned(),
            )
        })
        .collect()
}

#[test]
fn a_menu_command_naming_each_reserved_word_is_refused_with_elem_and_word() {
    for (written, word) in [
        ("vault.lease", "lease"),
        ("secrets.introduce", "introduce"),
        ("vault:showOnce", "show-once"),
        ("show_once", "show-once"),
        ("vault/lease", "lease"),
    ] {
        assert_eq!(
            refused(with_menu(written)),
            [("menu:0".to_owned(), word.to_owned())],
            "{written}"
        );
    }
}

#[test]
fn an_action_command_a_workflow_and_a_block_slot_set_and_message_key_are_walked() {
    let mut d = doc("board");
    d.actions = vec![
        item(
            "action:1",
            ActionDoc {
                trigger: Trigger::Button,
                at: None,
                target: ActionTarget::Command {
                    source: 1,
                    command: "vault.lease".into(),
                },
                confirm: None,
            },
        ),
        item(
            "action:2",
            ActionDoc {
                trigger: Trigger::Button,
                at: None,
                target: ActionTarget::Workflow(Reference::parse("workflow:introduce").unwrap()),
                confirm: None,
            },
        ),
    ];
    d.messages.push(item(
        "message:lease/en",
        MessageDoc {
            key: "lease".into(),
            lang: "en".into(),
            message: "A sentence may say lease and introduce.".into(),
        },
    ));
    let got = refused(d);
    assert!(
        got.contains(&("action:1".into(), "lease".into())),
        "{got:?}"
    );
    assert!(
        got.contains(&("action:2".into(), "introduce".into())),
        "{got:?}"
    );
    assert!(
        got.iter()
            .any(|(e, w)| e == "message:lease/en" && w == "lease")
    );
    assert_eq!(
        got.len(),
        3,
        "the TEXT of a message is never walked: {got:?}"
    );
}

#[test]
fn a_child_menu_line_is_walked() {
    let mut parent = menu_line("person.edit");
    parent.v.kind = MenuKind::Menu;
    let mut child = menu_line("x.lease");
    child.elem = Some(elem("menu:0.0"));
    parent.v.children = vec![child];
    let mut d = doc("board");
    d.menu = vec![parent];
    assert_eq!(refused(d), [("menu:0.0".to_owned(), "lease".to_owned())]);
}

#[test]
fn similar_but_allowed_words_pass() {
    for written in [
        "lease-time",
        "person.leasing",
        "release",
        "introduction",
        "please",
        "show.once.more",
        "vault.list",
        "person.edit",
    ] {
        assert_eq!(refused(with_menu(written)), [], "{written}");
    }
}

#[test]
fn the_code_has_texts_in_both_languages() {
    for texts in [TEXTS_EN, TEXTS_DE] {
        assert!(texts.contains("layout-error-vault-word-forbidden = {$elem}"));
    }
}
