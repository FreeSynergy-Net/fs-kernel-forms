//! A layout to rows and back (the proof that the table columns hold everything the model says), and the rows against the specs.
#![allow(clippy::too_many_lines)] // one fixture that touches every table
#[path = "../../fs-forms-layout/tests/support/param_text.rs"]
mod param_text;
use param_text::ParamText as _;

use fs_forms_layout::*;
use fs_forms_store::*;
use fs_kernel_types::ObjectId;

mod rows_fixture;
use rows_fixture::{layout, meta};

#[test]
fn rows_fit_the_table_specs() {
    let rows = to_rows(&layout(), &meta()).unwrap();
    assert_eq!(validate(&rows), Vec::<String>::new());
    for t in [
        "forms_layout",
        "forms_requires",
        "forms_source",
        "forms_menu",
        "forms_page",
        "forms_block",
        "forms_binding",
        "forms_binding_scheme",
        "forms_action",
        "forms_view",
        "forms_view_order",
        "forms_message",
    ] {
        assert!(rows.tables.contains_key(t), "{t}");
    }
    assert_eq!(rows.tables["forms_binding_scheme"].len(), 2);
    assert_eq!(rows.tables["forms_menu"].len(), 5);
}

#[test]
fn layout_to_rows_and_back_is_the_same_layout() {
    let l = layout();
    let rows = to_rows(&l, &meta()).unwrap();
    let back = from_rows(&rows, &meta().id).unwrap();
    assert_eq!(back, l);
    assert_eq!(back.digest(), l.digest());
}

#[test]
fn unknown_id_and_broken_rows_are_reported() {
    let rows = to_rows(&layout(), &meta()).unwrap();
    let e = from_rows(&rows, &LayoutId(ObjectId([2; 16]))).unwrap_err();
    assert_eq!(e[0].code(), LayoutCode::Unknown);
    let mut bad = rows.clone();
    bad.tables.get_mut("forms_page").unwrap()[0][5] = Cell::Text("sideways".into());
    assert!(
        validate(&bad)
            .iter()
            .any(|p| p.contains("not in the word list"))
    );
    let mut nulled = rows.clone();
    nulled.tables.get_mut("forms_page").unwrap()[0][4] = Cell::Null;
    assert!(validate(&nulled).iter().any(|p| p.contains("NOT NULL")));
    // N6c: a row with a cell too few is reported
    let mut short = rows.clone();
    short.tables.get_mut("forms_page").unwrap()[0].pop();
    assert!(validate(&short).iter().any(|p| p.contains("cells for")));
    // an unknown word is a code, never a substitute value
    let e = from_rows(&bad, &meta().id).unwrap_err();
    assert_eq!(
        (e[0].code(), e[0].param_text("cause")),
        (LayoutCode::StoreBroken, Some("rows"))
    );
    assert!(e[0].param_text("detail").unwrap().contains("sideways"));
    let mut dead_elem = rows;
    dead_elem.tables.get_mut("forms_page").unwrap()[0][2] = Cell::Text("Not Valid".into());
    assert_eq!(
        from_rows(&dead_elem, &meta().id).unwrap_err()[0].code(),
        LayoutCode::ElemMissing
    );
}

#[test]
fn a_sample_section_is_refused_by_the_rows_never_dropped_and_without_it_they_are_made() {
    assert!(to_rows(&layout(), &meta()).is_ok());
    let mut doc = layout().to_doc();
    doc.sample = Some("[sample]\nseed = 1\n".into());
    let l = doc.check(&OpenCatalog, &Limits::declared()).unwrap();
    let e = to_rows(&l, &meta()).unwrap_err();
    assert_eq!(e.code(), LayoutCode::ExportFailed);
    assert_eq!(e.param_text("kind"), Some("sample-not-supported-yet"));
}

#[test]
fn a_standard_line_without_its_word_reads_as_the_program_line() {
    let mut rows = to_rows(&layout(), &meta()).unwrap();
    for row in rows.tables.get_mut("forms_menu").unwrap() {
        for cell in row.iter_mut() {
            if *cell == Cell::Text("help".into()) {
                *cell = Cell::Null;
            }
        }
    }
    let back = from_rows(&rows, &meta().id).unwrap();
    let kinds = format!("{back:?}");
    assert!(kinds.contains("Standard(Program)"), "{kinds}");
}
