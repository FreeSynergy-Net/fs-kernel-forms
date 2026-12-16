//! The detail form (`single-record`) of a sample module shows the record the list shows: asked with the id of a list row it answers that record
//! (same id, same values), for a generated list and for a fixed one; an id nobody has stays a refusal `404` (no UUID) or an empty page (a UUID).
//!
//! Pattern: Characterization test of the Fake Object `SampleModule` (define once: the list holds the record, the detail is a view of it).
#![allow(dead_code)] // module_support serves several test files

mod module_support;

use fs_forms_testdata::{Anchor, Period, SampleBuilder, SampleModule, SampleSpec, SetWish};
use fs_interfaces::module::{ModuleRead, Page, PageQuery};
use fs_types::Zone;
use module_support::{cx, module, run};

const LIST: &str = "rows@1.1.0";
const DETAIL: &str = "single-record@1.3.0";

fn spec(sets: Vec<SetWish>) -> SampleSpec {
    SampleSpec {
        seed: 9,
        anchor: Anchor {
            period: Period::Month(2026, 11),
            zone: Zone::iana("Europe/Berlin").expect("zone"),
        },
        sets,
        forbid: Vec::new(),
    }
}

fn generated() -> SampleModule {
    let list = SetWish::new("rows@^1.0.0", "Group", 6);
    let detail = SetWish::new("single-record@^1.2.0", "Group", 6)
        .full()
        .fields(&["kind", "description"]);
    module(
        &SampleBuilder::new(spec(vec![list, detail]))
            .build()
            .expect("builds"),
    )
}

fn fixed() -> SampleModule {
    let list = SetWish::new("rows@^1.0.0", "Group", 0).fixed("groups.sample");
    let detail = SetWish::new("single-record@^1.2.0", "Group", 3)
        .full()
        .fields(&["kind", "members"]);
    module(
        &SampleBuilder::new(spec(vec![list, detail]))
            .build()
            .expect("builds"),
    )
}

fn ask(m: &SampleModule, form: &str, scope: &str) -> Result<Page, u16> {
    let mut q = PageQuery::default();
    form.clone_into(&mut q.form);
    scope.clone_into(&mut q.scope);
    run(m.page(&cx("p"), q)).map_err(|r| r.status().code())
}

fn same_values_for_every_row(m: &SampleModule, list: &str) {
    let rows = ask(m, list, "all").expect("list");
    assert!(rows.total.unwrap_or(0) > 0);
    for row in &rows.records {
        let one = ask(m, DETAIL, &row.id).expect("detail");
        assert_eq!(one.records.len(), 1, "{}", row.id);
        let got = &one.records[0];
        assert_eq!(got.id, row.id);
        assert!(!got.values.is_empty(), "{}: shows something", row.id);
        // every text the detail shows is a text of the list row (nothing invented); the detail may name a field differently
        for v in &got.values {
            assert!(
                row.values.iter().any(|w| w.text == v.text),
                "{}: {:?} is not a value of the list row",
                row.id,
                v
            );
        }
        // the first value of the list row is its name (the label): the detail shows it too
        let name = row
            .values
            .iter()
            .find(|w| w.path == "name" || w.path == "label")
            .expect("name");
        assert!(
            got.values.iter().any(|v| v.text == name.text),
            "{}: the name is shown",
            row.id
        );
    }
}

#[test]
fn a_generated_list_row_opens_as_the_same_record() {
    let m = generated();
    // the list is the first of the set of the form `rows`; the single-record table has its own ids
    same_values_for_every_row(&m, LIST);
}

#[test]
fn a_fixed_list_row_opens_as_the_same_record() {
    same_values_for_every_row(&fixed(), LIST);
}

#[test]
fn an_unknown_id_is_still_refused_or_empty() {
    for m in [generated(), fixed()] {
        assert_eq!(ask(&m, DETAIL, "no-uuid").err(), Some(404));
        assert_eq!(
            ask(&m, DETAIL, "urn:fs-sample:rows@1.1.0:999").err(),
            Some(404)
        );
        let empty =
            ask(&m, DETAIL, "urn:uuid:00000000-0000-7000-8000-0000000000ff").expect("empty");
        assert_eq!(empty.total, Some(0));
    }
}
