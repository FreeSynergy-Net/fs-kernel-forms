//! The frame `tabs` with `from = "places"` (the default): its children are two places that show the same source, named by the
//! children themselves (`fixtures/tabs/views-tabs.toml`). Pure checks over the read description and the composed nodes.
//!
//! Pattern: Specification (small pure checks over the read description).

use std::path::Path;

use fs_forms_exchange::{Format, read_layout};
use fs_forms_layout::{Layout, Limits, OpenCatalog};
use fs_forms_run::{Blocks, Composition, HostState, Node, compose, view_of};

const TEXT: &str = include_str!("fixtures/tabs/views-tabs.toml");

fn layout(text: &str) -> Layout {
    read_layout(&mut text.as_bytes(), Path::new("board.toml"), Format::Toml)
        .expect("reads")
        .check(&OpenCatalog, &Limits::declared())
        .expect("checks")
}

fn composed(text: &str, lang: &str) -> Composition {
    compose(&view_of(&layout(text), lang), &Blocks::standard())
}

/// The name, title and source of the children of the tabs frame, in order.
fn children(comp: &Composition) -> Vec<(String, Option<String>, String)> {
    let kids = comp.screens[0]
        .nodes
        .iter()
        .find_map(|n| match n {
            Node::Frame {
                frame, children, ..
            } if frame == "tabs" => Some(children),
            _ => None,
        })
        .expect("the frame is a node");
    kids.iter()
        .filter_map(|n| match n {
            Node::Block {
                name, title, block, ..
            } => Some((
                name.clone().unwrap_or_default(),
                title.clone(),
                block.clone(),
            )),
            _ => None,
        })
        .collect()
}

#[test]
fn the_strict_check_of_the_real_catalog_finds_no_problem() {
    let doc =
        read_layout(&mut TEXT.as_bytes(), Path::new("board.toml"), Format::Toml).expect("reads");
    let found = doc.check(&Blocks::rules(), &Limits::declared());
    assert!(found.is_ok(), "{:?}", found.err());
}

#[test]
fn two_children_of_one_source_are_both_composed_and_the_page_is_ready() {
    let comp = composed(TEXT, "en");
    assert_eq!(comp.state, HostState::Ready, "{:?}", comp.lacking);
    let names: Vec<String> = children(&comp).into_iter().map(|c| c.0).collect();
    assert_eq!(names, ["board", "table"]);
}

#[test]
fn the_labels_are_the_titles_in_the_language_of_the_session() {
    let en: Vec<_> = children(&composed(TEXT, "en"))
        .into_iter()
        .map(|c| c.1)
        .collect();
    let de: Vec<_> = children(&composed(TEXT, "de"))
        .into_iter()
        .map(|c| c.1)
        .collect();
    assert_eq!(en, [Some("Board".to_owned()), Some("List".to_owned())]);
    assert_eq!(de, [Some("Tafel".to_owned()), Some("Liste".to_owned())]);
}
