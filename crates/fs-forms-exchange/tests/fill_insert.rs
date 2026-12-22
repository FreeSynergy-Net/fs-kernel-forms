//! An `insert` op of a fill adds one menu entry or action beside an anchor of the manager template; every refusal is typed.
//!
//! Pattern: none (tests).

#[path = "../../fs-forms-layout/tests/support/param_text.rs"]
mod param_text;
use param_text::ParamText as _;

use std::path::Path;

use fs_forms_exchange::{Format, read_layout};
use fs_forms_layout::{LayoutCode, LayoutDoc, Limits, OpenCatalog};
use fs_kernel_types::coded::Coded;

const HEAD: &str = r#"schema = 4
kind = "fill"
uses = "manager@>=1.0, <2.0"
id = "people"
extends = "net.example.People"

[param]
title = "people-title"
contract = "person@>=0.0.1, <0.1.0"
type = "Profile"
list-block = "grid"
list-columns = "none"
create-command = "person.profile.create"
update-command = "person.profile.update"
delete-command = "person.profile.delete"
"#;

const MENU: &str = r#"
[[op]]
op = "insert"
kind = "menu"
new = "menu:edit.create-ai"
anchor = "menu:edit.create"
position = "after"
[op.with]
kind = "command"
source = 1
command = "person.ai.create"
label = "people-new-ai"
"#;

const ACTION: &str = r#"
[[op]]
op = "insert"
kind = "action"
new = "action:toolbar.create-ai"
anchor = "action:toolbar.create"
position = "after"
[op.with]
at = "block:records/toolbar"
trigger = "menu"
source = 1
command = "person.ai.create"
"#;

fn read(parts: &[&str]) -> Result<LayoutDoc, Vec<Coded<LayoutCode>>> {
    let fill = parts.concat();
    read_layout(&mut fill.as_bytes(), Path::new("p.fill.toml"), Format::Toml)
}

fn causes(parts: &[&str]) -> Vec<(LayoutCode, String)> {
    read(parts)
        .expect_err("refused")
        .iter()
        .map(|c| (c.code(), c.param_text("cause").unwrap_or("-").to_owned()))
        .collect()
}

fn ids<T>(items: &[fs_forms_layout::Item<T>]) -> Vec<&str> {
    items
        .iter()
        .filter_map(|i| i.elem.as_ref().map(fs_forms_layout::ElemId::as_str))
        .collect()
}

#[test]
fn a_menu_entry_is_inserted_after_its_anchor_and_the_description_checks() {
    let doc = read(&[HEAD, MENU]).expect("expand");
    let edit = &doc
        .menu
        .iter()
        .find(|m| m.elem.as_ref().is_some_and(|e| e.as_str() == "menu:edit"))
        .expect("edit")
        .v;
    let at = ids(&edit.children)
        .iter()
        .position(|e| *e == "menu:edit.create")
        .expect("anchor");
    assert_eq!(ids(&edit.children)[at + 1], "menu:edit.create-ai");
    let new = &edit.children[at + 1].v;
    assert_eq!(new.command, Some((1, "person.ai.create".to_owned())));
    assert_eq!(new.label_key.as_deref(), Some("people-new-ai"));
    doc.check(&OpenCatalog, &Limits::default()).expect("check");
}

#[test]
fn an_action_is_inserted_after_its_anchor_and_the_description_checks() {
    let doc = read(&[HEAD, ACTION]).expect("expand");
    let all = ids(&doc.actions);
    let at = all
        .iter()
        .position(|e| *e == "action:toolbar.create")
        .expect("anchor");
    assert_eq!(all[at + 1], "action:toolbar.create-ai");
    doc.check(&OpenCatalog, &Limits::default()).expect("check");
}

#[test]
fn both_inserts_together_and_before_and_children_positions() {
    let before = MENU.replace("\"after\"", "\"before\"");
    let doc = read(&[HEAD, &before, ACTION]).expect("expand");
    let edit = doc
        .menu
        .iter()
        .find(|m| m.elem.as_ref().is_some_and(|e| e.as_str() == "menu:edit"))
        .expect("edit");
    assert_eq!(ids(&edit.v.children)[0], "menu:edit.create-ai");
    let last = MENU
        .replace("\"after\"", "\"last-child\"")
        .replace("anchor = \"menu:edit.create\"", "anchor = \"menu:edit\"");
    let doc = read(&[HEAD, &last]).expect("expand");
    let edit = doc
        .menu
        .iter()
        .find(|m| m.elem.as_ref().is_some_and(|e| e.as_str() == "menu:edit"))
        .expect("edit");
    assert_eq!(ids(&edit.v.children).last(), Some(&"menu:edit.create-ai"));
}

#[test]
fn an_unknown_anchor_is_refused_with_its_cause() {
    let menu = MENU.replace("anchor = \"menu:edit.create\"", "anchor = \"menu:gone\"");
    assert_eq!(
        causes(&[HEAD, &menu]),
        [(LayoutCode::FillOpConflict, "anchor-removed".to_owned())]
    );
    let action = ACTION.replace(
        "anchor = \"action:toolbar.create\"",
        "anchor = \"action:gone\"",
    );
    assert_eq!(
        causes(&[HEAD, &action]),
        [(LayoutCode::FillOpConflict, "anchor-removed".to_owned())]
    );
}

#[test]
fn a_new_id_that_exists_is_refused() {
    let menu = MENU.replace("menu:edit.create-ai", "menu:edit.update");
    assert_eq!(
        causes(&[HEAD, &menu]),
        [(LayoutCode::FillOpConflict, "result-invalid".to_owned())]
    );
    let action = ACTION.replace("action:toolbar.create-ai", "action:toolbar.update");
    assert_eq!(
        causes(&[HEAD, &action]),
        [(LayoutCode::FillOpConflict, "result-invalid".to_owned())]
    );
}

#[test]
fn an_insert_that_breaks_a_rule_of_the_description_fails_the_check() {
    let menu = MENU.replace("source = 1", "source = 9"); // no such source
    let doc = read(&[HEAD, &menu]).expect("expand does not check");
    assert!(doc.check(&OpenCatalog, &Limits::default()).is_err());
    let action = ACTION.replace("block:records/toolbar", "block:nowhere");
    let doc = read(&[HEAD, &action]).expect("expand does not check");
    assert!(doc.check(&OpenCatalog, &Limits::default()).is_err());
}

#[test]
fn the_body_must_fit_the_kind_and_must_be_there() {
    let wrong = MENU.replace("kind = \"menu\"", "kind = \"page\"");
    assert!(read(&[HEAD, &wrong]).is_err());
    let none = "\n[[op]]\nop = \"insert\"\nkind = \"menu\"\nnew = \"menu:x\"\nanchor = \"menu:edit\"\nposition = \"after\"\n";
    assert!(read(&[HEAD, none]).is_err());
    let extra = MENU.replace("source = 1", "source = 1\nnonsense = 2");
    assert!(read(&[HEAD, &extra]).is_err());
}

#[test]
fn a_move_is_still_refused() {
    let mv = r#"
[[op]]
op = "move"
kind = "menu"
elem = "menu:edit.update"
anchor = "menu:edit.create"
position = "before"
"#;
    assert_eq!(
        causes(&[HEAD, mv]),
        [(LayoutCode::FillOpConflict, "field-unknown".to_owned())]
    );
}
