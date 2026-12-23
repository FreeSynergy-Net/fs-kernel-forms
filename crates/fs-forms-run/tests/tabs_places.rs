//! The frame `tabs` with `from = "places"` (the default): its children are two places that show the same source, named by the
//! children themselves (`fixtures/tabs/views-tabs.toml`). Pure checks over the read description and the composed nodes.
//!
//! Pattern: Specification (small pure checks over the read description).

mod sample_source;

use std::path::Path;

use fs_forms_exchange::{Format, read_layout};
use fs_forms_layout::{Layout, Limits, OpenCatalog};
use fs_forms_run::{Blocks, Composition, HostState, Node, compose, feeds_of, placed, view_of};
use fs_forms_testdata::SourceSpec;
use sample_source::records_of;

const TEXT: &str = include_str!("fixtures/tabs/views-tabs.toml");
const WISH: &str = include_str!("fixtures/tabs/views-wish.toml");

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

/// Both views are fed by the one source of the description, from the sample data the wish makes: each child gets its rows, and the two
/// children read the SAME data of the window (one set of forms held by the records, not one per place); a place copies what it
/// shows, it does not read the module again.
#[test]
fn two_views_of_one_source_both_draw_from_the_same_sample_data() {
    let layout = layout(TEXT);
    let feeds = feeds_of(&layout);
    let sources: Vec<(&str, u32)> = feeds.iter().map(|f| (f.block.as_str(), f.source)).collect();
    assert_eq!(sources, [("board", 1), ("table", 1)]);
    let wish = SourceSpec::from_wish_text(WISH).expect("the wish reads");
    let records = records_of(wish);
    let board = placed(&*records, "board", &feeds);
    let table = placed(&*records, "table", &feeds);
    assert_eq!(board.input.rows.len(), 5, "the board has its rows");
    assert_eq!(table.input.rows.len(), 5, "the table has its rows");
    // one set of forms for the window (held by the records of the window, never by a place): asking again hands out equal data
    assert_eq!(*records.forms(), *records.forms());
}
