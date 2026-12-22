//! A word of a template is required exactly when it is still there after the ops of the fill (MT-1b), on the embedded manager.
//!
//! Pattern: none (tests).

#[path = "../../fs-forms-layout/tests/support/param_text.rs"]
mod param_text;
use param_text::ParamText as _;

use std::path::Path;

use fs_forms_exchange::{Format, read_layout};
use fs_forms_layout::{LayoutCode, LayoutDoc};
use fs_kernel_types::coded::Coded;

const HEAD: &str = r#"schema = 4
kind = "fill"
uses = "manager@>=1.0, <2.0"
id = "keepers"
extends = "net.example.Keepers"

[param]
title = "keepers-title"
contract = "person@>=0.0.1, <0.1.0"
type = "Profile"
list-block = "grid"
list-columns = "none"
create-command = "person.profile.create"
update-command = "person.profile.update"
"#;

const DELETE: &str = "delete-command = \"person.profile.delete\"\n";

const NO_MENU_DELETE: &str = r#"
[[op]]
op = "remove"
kind = "menu"
elem = "menu:edit.delete"
"#;

const NO_ACTION_DELETE: &str = r#"
[[op]]
op = "remove"
kind = "action"
elem = "action:delete"

[[op]]
op = "remove"
kind = "action"
elem = "action:toolbar.delete"

[[op]]
op = "remove"
kind = "action"
elem = "action:list.delete"
"#;

fn read(parts: &[&str]) -> Result<LayoutDoc, Vec<Coded<LayoutCode>>> {
    let fill = parts.concat();
    read_layout(&mut fill.as_bytes(), Path::new("k.fill.toml"), Format::Toml)
}

fn problems(parts: &[&str]) -> Vec<(LayoutCode, String, String)> {
    read(parts)
        .expect_err("problems")
        .iter()
        .map(|c| {
            let of = |k| c.param_text(k).unwrap_or("-").to_owned();
            (c.code(), of("param"), of("line"))
        })
        .collect()
}

#[test]
fn a_word_the_ops_took_away_needs_no_value() {
    let doc = read(&[HEAD, NO_MENU_DELETE, NO_ACTION_DELETE]).expect("expand");
    assert_eq!(doc.actions.len(), 5);
}

#[test]
fn a_value_for_a_word_that_is_gone_is_refused_with_its_line() {
    assert_eq!(
        problems(&[HEAD, DELETE, NO_MENU_DELETE, NO_ACTION_DELETE]),
        [(
            LayoutCode::FillParamUnused,
            "delete-command".to_owned(),
            "15".to_owned()
        )]
    );
}

#[test]
fn a_word_still_used_elsewhere_stays_required() {
    // the menu line still names the word (the actions that name it are dropped by the expander, so only a menu line keeps it)
    assert_eq!(
        problems(&[HEAD, NO_ACTION_DELETE]),
        [(
            LayoutCode::FillParamMissing,
            "delete-command".to_owned(),
            "7".to_owned()
        )]
    );
}

#[test]
fn a_fill_without_the_delete_word_has_no_delete_action_and_no_error() {
    // only the menu line of the template is taken away; the actions that name the delete word are dropped by the expander
    let doc = read(&[HEAD, NO_MENU_DELETE]).expect("expand");
    assert!(
        doc.actions
            .iter()
            .all(|a| !format!("{:?}", a.v.target).contains("delete")),
        "no delete action is left"
    );
    assert_eq!(
        doc.actions.len(),
        5,
        "create, update, toolbar create, toolbar update, list update"
    );
}
