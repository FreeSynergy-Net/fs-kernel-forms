//! The mounted frame `tabs` over its own children (`from = "places"`): the first child is open, the names are the children with their
//! titles as labels.
//!
//! Pattern: none (tests; the real frame over parts made by hand, see `views_harness`).

use fs_components_core::named_children::NamedChildren;

use super::places_names::PlaceNames;
use super::views_harness::{Views, child};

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
