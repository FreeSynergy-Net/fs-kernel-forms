//! `groups.sample` also serves the form of ONE record (`single-record@^1.2.0`, the form of the module `group`): the same records as the list (same
//! id, same values), so a description only says `fixed = "groups.sample"` on the detail set too. The declaration is the `single-record@1.2.0` of
//! the module: label `name`, fields kind / description / created / members; the fields the data do not carry stay without a value.
//!
//! Pattern: Characterization test of the Object Mother `RowsSample` (one source, several forms, one record set).
#![allow(dead_code)] // module_support serves several test files

mod module_support;

use fs_forms_testdata::{Anchor, Period, SampleBuilder, SampleModule, SampleSpec, SetWish};
use fs_kernel_interfaces::module::{ModuleRead, Page, PageQuery};
use fs_kernel_types::Zone;
use module_support::{cx, module, run};

const LIST: &str = "rows@1.2.0";
const DETAIL: &str = "single-record@1.3.0";

fn groups() -> SampleModule {
    let sets = vec![
        SetWish::new("rows@^1.0.0", "Group", 0).fixed("groups.sample"),
        SetWish::new("single-record@^1.2.0", "Group", 0).fixed("groups.sample"),
    ];
    let spec = SampleSpec {
        seed: 1,
        anchor: Anchor {
            period: Period::Month(2026, 12),
            zone: Zone::iana("Europe/Berlin").expect("zone"),
        },
        sets,
        forbid: Vec::new(),
    };
    module(&SampleBuilder::new(spec).build().expect("builds"))
}

fn ask(m: &SampleModule, form: &str, scope: &str) -> Result<Page, u16> {
    let mut q = PageQuery::default();
    form.clone_into(&mut q.form);
    scope.clone_into(&mut q.scope);
    run(m.page(&cx("p"), q)).map_err(|r| r.status().code())
}

#[test]
fn every_list_row_opens_as_the_same_record() {
    let m = groups();
    let rows = ask(&m, LIST, "").expect("list");
    assert_eq!(rows.records.len(), 6);
    for row in &rows.records {
        let one = ask(&m, DETAIL, &row.id).expect("detail");
        assert_eq!(one.records.len(), 1, "{}", row.id);
        let got = &one.records[0];
        assert_eq!(got.id, row.id, "same id");
        // same values: every value of the list row (name, kind, members) is on the page of the record, by field and text
        for v in &row.values {
            assert!(
                got.values
                    .iter()
                    .any(|w| w.path == v.path && w.text == v.text),
                "{}: {:?} missing on the page",
                row.id,
                v
            );
        }
        assert_eq!(got.values.len(), row.values.len(), "nothing made up");
    }
}

#[test]
fn an_unknown_id_is_refused_or_empty() {
    let m = groups();
    for scope in ["", "all", "no-uuid", "urn:fs-sample:groups.sample:99"] {
        assert_eq!(ask(&m, DETAIL, scope).err(), Some(404), "{scope:?}");
    }
    let empty = ask(&m, DETAIL, "urn:uuid:00000000-0000-7000-8000-0000000000ff").expect("empty");
    assert_eq!(empty.total, Some(0));
}

/// The sample section of the description of `fs-groups` after the edit: the detail set (source 2) names the fixed source.
const SECTION: &str = r#"
[sample]
seed = 9
anchor = { month = "2026-11", zone = "Europe/Berlin" }

[[sample.set]]
source = 1
form = "rows@^1.0.0"
type = "Group"
fixed = "groups.sample"

[[sample.set]]
source = 2
form = "single-record@^1.2.0"
type = "Group"
fixed = "groups.sample"
"#;

/// The starter holds ONE module per `[[source]]`: the detail module has no list of its own, yet answers the id of a row of the list module.
#[test]
fn the_detail_module_of_its_own_answers_the_ids_of_the_list_module() {
    let read = fs_forms_testdata::read_sample(SECTION)
        .expect("reads")
        .expect("section");
    assert_eq!(read.sets.len(), 2);
    let build = |at: usize| {
        let spec = SampleSpec {
            seed: 9,
            anchor: Anchor {
                period: Period::Month(2026, 11),
                zone: Zone::iana("Europe/Berlin").expect("zone"),
            },
            sets: vec![{
                let mut wish = read.sets[at].wish.clone();
                "Group".clone_into(&mut wish.data_type);
                wish
            }],
            forbid: Vec::new(),
        };
        module(&SampleBuilder::new(spec).build().expect("builds"))
    };
    let (list, detail) = (build(0), build(1));
    let rows = ask(&list, LIST, "").expect("list");
    for row in &rows.records {
        let one = ask(&detail, DETAIL, &row.id).expect("detail");
        assert_eq!(one.records.len(), 1, "{}", row.id);
        assert_eq!(one.records[0].id, row.id);
    }
}
