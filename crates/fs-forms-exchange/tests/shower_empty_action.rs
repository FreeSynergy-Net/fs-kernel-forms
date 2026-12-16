//! The optional command of the shower's empty page (template 1.1.0): a fill that sets `empty-command` gets the action at the empty
//! place, a fill that does not stays what it was (the action is dropped, no error).
//!
//! Pattern: none (tests).

use std::path::Path;

use fs_forms_exchange::{Format, read_layout};
use fs_forms_layout::LayoutDoc;

const HEAD: &str = r#"schema = 4
kind = "fill"
uses = "shower@>=1.0, <2.0"
id = "looker"
extends = "net.example.Looker"

[param]
title = "looker-title"
contract = "picture@>=0.0.1, <0.1.0"
type = "Picture"
many-block = "tile-grid"
one-block = "lightbox"
one-scope = "all"
"#;

fn read(extra: &str) -> LayoutDoc {
    let fill = format!("{HEAD}{extra}");
    read_layout(&mut fill.as_bytes(), Path::new("l.fill.toml"), Format::Toml).expect("expand")
}

#[test]
fn a_fill_without_the_word_has_no_action_and_no_error() {
    assert_eq!(read("").actions.len(), 0);
}

#[test]
fn a_fill_with_the_word_has_the_action_at_the_empty_place() {
    let doc = read("empty-command = \"picture.add\"\n");
    assert_eq!(doc.actions.len(), 1);
    let action = format!("{:?}", doc.actions[0].v);
    for part in ["block:objects/empty", "picture.add"] {
        assert!(action.contains(part), "{action}");
    }
}
