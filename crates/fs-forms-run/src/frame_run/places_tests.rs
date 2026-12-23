//! The mounted frame `tabs` over its own children (`from = "places"`): the first child is open, a press on another name opens it,
//! and nothing but the frame knows. What the frame draws is seen by the names of the children it asks for.
//!
//! Pattern: none (tests; the real frame over parts made by hand).

use std::sync::{Arc, Mutex, PoisonError};

use fs_components::blinc::layout::div::div;
use fs_components_core::named_children::NamedChildren;

use super::places_names::PlaceNames;
use crate::SourceId;
use crate::draw::Ctx;
use crate::draw::mounts::tabs_tests::toolkit;
use crate::draw::place_tests::ctx as tests_ctx;
use crate::frame_run::{DrawChild, FramePart, MountedFrame};
use crate::parts::Part;
use crate::place_info::PlaceInfo;

const ELEM: &str = "frame:board/views";

fn child(name: &str, title: Option<&str>) -> Part {
    Part::Block {
        name: Some(name.to_owned()),
        place: "tab".to_owned(),
        elem: format!("block:board/views/{name}"),
        block: "board".to_owned(),
        source: SourceId::UNSAID,
        title: title.map(str::to_owned),
        text: None,
        info: PlaceInfo::default(),
    }
}

/// A frame of two places with its mount.
pub(crate) struct Views {
    pub(crate) ctx: Ctx,
    pub(crate) info: PlaceInfo,
    pub(crate) children: Vec<Part>,
}

impl Views {
    pub(crate) fn new() -> Self {
        toolkit();
        Self {
            ctx: tests_ctx(),
            info: PlaceInfo::default(),
            children: vec![child("board", Some("Board")), child("list", Some("List"))],
        }
    }

    fn part(&self) -> FramePart<'_> {
        FramePart {
            elem: ELEM,
            info: &self.info,
            children: &self.children,
        }
    }

    pub(crate) fn mounted(&self) -> Arc<dyn MountedFrame> {
        self.ctx
            .mounts
            .frame("tabs", &self.part(), &self.ctx)
            .expect("the frame is mounted")
    }

    /// Draws the frame; the names of the children it drew.
    pub(crate) fn draw(&self) -> Vec<String> {
        let drawn = Arc::new(Mutex::new(Vec::new()));
        let seen = drawn.clone();
        let child: DrawChild = Arc::new(move |part, _, _| {
            if let Part::Block { name, .. } = part {
                seen.lock()
                    .unwrap_or_else(PoisonError::into_inner)
                    .push(name.clone().unwrap_or_default());
            }
            div()
        });
        let _ = self
            .mounted()
            .draw(&self.part(), &self.ctx, (800.0, 600.0), &child);
        let drawn = drawn.lock().unwrap_or_else(PoisonError::into_inner);
        drawn.clone()
    }
}

#[test]
fn without_a_setting_the_first_child_is_open() {
    let views = Views::new();
    assert_eq!(views.draw(), ["board"]);
}

#[test]
fn the_names_are_the_children_with_their_titles_as_labels_and_the_first_is_chosen() {
    let views = Views::new();
    let names = PlaceNames::of_parts(&views.children);
    let seen: Vec<(String, String)> = names
        .names()
        .into_iter()
        .map(|n| (n.key, n.label))
        .collect();
    assert_eq!(
        seen,
        [
            ("board".to_owned(), "Board".to_owned()),
            ("list".to_owned(), "List".to_owned())
        ]
    );
    assert_eq!(names.chosen().as_deref(), Some("board"));
}

#[test]
fn a_child_without_a_title_is_labelled_by_its_name_and_an_unknown_choice_changes_nothing() {
    let names = PlaceNames::of_parts(&[child("board", None), child("list", None)]);
    assert_eq!(names.names()[1].label, "list");
    names.choose(Some("list"));
    assert_eq!(names.chosen().as_deref(), Some("list"));
    names.choose(Some("gantt"));
    assert_eq!(names.chosen().as_deref(), Some("list"));
}
