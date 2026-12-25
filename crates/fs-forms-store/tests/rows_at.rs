//! The stored `at` of an action: an invalid one is a coded problem, never dropped; a drop action that lost it is told.
#[path = "../../fs-forms-layout/tests/support/param_text.rs"]
mod param_text;
use param_text::ParamText as _;

use fs_forms_layout::*;
use fs_forms_store::*;

mod rows_fixture;
use rows_fixture::{layout, meta};

#[test]
fn an_invalid_stored_at_is_a_coded_problem_never_dropped() {
    let rows = to_rows(&layout(), &meta()).unwrap();
    let at = &rows.tables["forms_action"][0][4];
    assert_eq!(*at, Cell::Text("block:main".into()), "column 4 is `at`");
    let mut bad = rows.clone();
    bad.tables.get_mut("forms_action").unwrap()[0][4] = Cell::Text("Not Valid".into());
    let e = from_rows(&bad, &meta().id).unwrap_err();
    assert!(
        e.iter().any(|p| p.code() == LayoutCode::StoreBroken
            && p.param_text("detail").is_some_and(|d| d.contains("`at`"))),
        "{e:?}"
    );
}

#[test]
fn old_bytes_without_at_are_told_not_filled_in() {
    // A drop action needs its `at`: rows that lost it are a coded refusal (`at-missing`), never a guessed place.
    let rows = to_rows(&layout(), &meta()).unwrap();
    let mut old = rows;
    old.tables.get_mut("forms_action").unwrap()[0][4] = Cell::Null;
    let e = from_rows(&old, &meta().id).unwrap_err();
    assert!(
        e.iter().any(|p| p.code() == LayoutCode::ActionInvalid
            && p.param_text("cause") == Some("at-missing")),
        "{e:?}"
    );
}
