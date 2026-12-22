//! The fixed Books of the module `table` (`table.books`): ten records of the type `Record`, the same as the sample file of the module.

mod fixed_support;

use fs_forms_testdata::{
    Anchor, Period, SampleBuilder, SampleCode, SampleRow, SampleSet, SampleSpec, SetWish,
    standard_fixed,
};
use fs_kernel_types::Zone;

const SOURCE: &str = "table.books";
const FORM: &str = "rows@^1.0.0";

/// The ten books of `fs-module-table/catalog/sample.toml`: title, pages, weight (as the file writes it).
const BOOKS: [(&str, &str, Option<&str>); 10] = [
    ("Pride and Prejudice", "432", Some("450 ucum:g")),
    ("Moby-Dick", "635", Some("1.2 ucum:kg")),
    ("Frankenstein", "280", Some("310 ucum:g")),
    ("Alice's Adventures in Wonderland", "200", None),
    ("The Picture of Dorian Gray", "254", None),
    ("Dracula", "418", None),
    ("The Time Machine", "118", Some("180 ucum:g")),
    ("Treasure Island", "292", None),
    ("Great Expectations", "505", None),
    ("The Adventures of Sherlock Holmes", "307", None),
];

fn spec(wish: SetWish) -> SampleSpec {
    SampleSpec {
        seed: 1,
        anchor: Anchor {
            period: Period::Month(2026, 11),
            zone: Zone::iana("Europe/Berlin").unwrap(),
        },
        sets: vec![wish],
        forbid: Vec::new(),
    }
}

fn wish() -> SetWish {
    SetWish::new(FORM, "Record", 0).fixed(SOURCE)
}

fn set() -> SampleSet {
    SampleBuilder::new(spec(wish())).build().expect("builds")
}

fn rows() -> Vec<SampleRow> {
    set().rows("rows@1.2.0").expect("rows")
}

#[test]
fn the_source_is_one_of_the_standard_ones() {
    assert!(standard_fixed().names().contains(&SOURCE));
    let registry = standard_fixed();
    let source = registry.get(SOURCE).expect("source");
    assert_eq!(source.data_type(), "Record");
    assert_eq!(
        source.now(&Zone::iana("Europe/Berlin").unwrap()).unwrap(),
        None
    );
}

#[test]
fn ten_rows_with_the_exact_values_of_the_sample_file() {
    let rows = rows();
    assert_eq!(rows.len(), 10);
    for (row, (title, pages, weight)) in rows.iter().zip(BOOKS) {
        assert_eq!(row.get("title"), Some(title));
        assert_eq!(row.get("pages"), Some(pages), "{title}");
        assert_eq!(row.get("weight"), weight, "{title}");
        assert_eq!(
            row.values.len(),
            2 + usize::from(weight.is_some()),
            "{title}: only the three columns"
        );
    }
}

#[test]
fn the_declaration_names_the_columns_of_the_kind() {
    let set = set();
    let declared = &set.declared[0];
    assert_eq!(declared.data_type, "Record");
    let map = |channel: &str| {
        declared
            .map
            .iter()
            .find(|(c, _)| c == channel)
            .map(|(_, f)| f.clone())
    };
    assert_eq!(map("label"), Some(vec!["title".to_owned()]));
    assert_eq!(
        map("columns"),
        Some(vec!["title".into(), "pages".into(), "weight".into()])
    );
    assert_eq!(map("state"), None, "no empty channel is declared");
    let names: Vec<&str> = declared.fields.iter().map(|(f, _)| f.as_str()).collect();
    assert!(
        !names.contains(&"label") && !names.contains(&"state"),
        "{names:?}"
    );
}

#[test]
fn the_same_twice() {
    assert_eq!(set().render(), set().render());
}

#[test]
fn an_unknown_name_is_still_refused() {
    let err = SampleBuilder::new(spec(SetWish::new(FORM, "Record", 0).fixed("table.nothing")))
        .build()
        .expect_err("refused");
    assert_eq!(err.code(), SampleCode::FixedUnknown);
}

#[test]
fn a_fixed_next_to_a_count_is_still_refused() {
    let err = SampleBuilder::new(spec(SetWish::new(FORM, "Record", 3).fixed(SOURCE)))
        .build()
        .expect_err("refused");
    assert_eq!(err.code(), SampleCode::FixedConflict);
}

#[test]
fn the_copy_equals_the_module_file_when_it_is_next_to_us() {
    let module = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../../../../fs-module-table/catalog/sample.toml");
    let Ok(theirs) = std::fs::read_to_string(&module) else {
        return; // the module repo is not checked out here (CI): the copy is not compared
    };
    let ours = std::fs::read_to_string(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("data/table-books.toml"),
    )
    .unwrap();
    assert!(
        ours.ends_with(&theirs),
        "data/table-books.toml is not the module's sample.toml (plus its one header comment)"
    );
}
