//! The creator template (`templates/creator.toml`, the third file of the shared registry next to `manager` and `shower`): one object
//! open in a surface, the tools of the surface in the side strip, the format commands in a bar above. A fill copies it and fills the
//! words; joined with the shower the words they share are one value.
//!
//! Pattern: none (tests).
#[path = "../../fs-forms-layout/tests/support/param_text.rs"]
mod param_text;
use param_text::ParamText as _;

use std::path::Path;

use fs_forms_exchange::{Format, read_layout};
use fs_forms_layout::{LayoutCode, LayoutDoc, Limits, OpenCatalog, PlaceNode};
use fs_kernel_types::coded::Coded;

const CREATOR: &str = r#"schema = 4
kind = "fill"
uses = "creator@>=1.0, <2.0"
id = "writer"
extends = "net.example.Writer"

[param]
title = "writer-title"
contract = "text@>=0.1, <0.2"
type = "Document"
surface-block = "code-editor"
one-scope = "opened"
"#;

fn read(text: &str) -> Result<LayoutDoc, Vec<Coded<LayoutCode>>> {
    read_layout(&mut text.as_bytes(), Path::new("w.fill.toml"), Format::Toml)
}

/// The names of the places of the first page, with their blocks, in order (frames are looked into).
fn places(doc: &LayoutDoc) -> Vec<(String, String)> {
    fn walk(nodes: &[fs_forms_layout::Item<PlaceNode>], out: &mut Vec<(String, String)>) {
        for n in nodes {
            match &n.v {
                PlaceNode::Block(b) => out.push((b.place.clone(), b.block.clone())),
                PlaceNode::Frame(f) => walk(&f.children, out),
                _ => {}
            }
        }
    }
    let mut out = Vec::new();
    walk(&doc.pages[0].v.places, &mut out);
    out
}

#[test]
fn the_creator_is_found_in_the_shared_registry_and_expands_to_a_checked_description() {
    let doc = read(CREATOR).expect("expand");
    assert_eq!(doc.key.frontend, "writer");
    assert_eq!(doc.sources[0].v.range, "text@>=0.1, <0.2");
    assert_eq!(doc.sources[0].v.data_type, "Document");
    let at = |place: &str| {
        places(&doc)
            .into_iter()
            .find(|(p, _)| p == place)
            .map(|(_, b)| b)
    };
    assert_eq!(at("main").as_deref(), Some("code-editor"), "the surface");
    assert_eq!(
        at("side").as_deref(),
        Some("toolbar"),
        "the tools of the surface"
    );
    assert_eq!(
        at("toolbar").as_deref(),
        Some("toolbar"),
        "the format commands"
    );
    assert_eq!(at("empty").as_deref(), Some("empty-state"));
    doc.check(&OpenCatalog, &Limits::default()).expect("check");
}

#[test]
fn every_word_of_the_creator_needs_its_value() {
    let fill = CREATOR.replace("surface-block = \"code-editor\"\n", "");
    let problems = read(&fill).expect_err("no surface block");
    assert_eq!(problems[0].code(), LayoutCode::FillParamMissing);
    assert_eq!(problems[0].param_text("param"), Some("surface-block"));
}

#[test]
fn shower_and_creator_in_one_fill_share_their_words() {
    let fill = CREATOR
        .replace(
            "uses = \"creator@>=1.0, <2.0\"",
            "uses = [\"shower@>=1.0, <2.0\", \"creator@>=1.0, <2.0\"]",
        )
        .replace(
            "one-scope = \"opened\"",
            "one-scope = \"{selected-list}\"\nmany-block = \"table\"\none-block = \"detail-page\"",
        );
    let doc = read(&fill).expect("expand the wiki shape");
    assert_eq!(
        doc.sources.len(),
        3,
        "two of the shower, one of the creator"
    );
    assert!(
        doc.sources.iter().all(|s| s.v.range == "text@>=0.1, <0.2"),
        "one contract for all"
    );
    assert_eq!(doc.pages.len(), 2);
}
