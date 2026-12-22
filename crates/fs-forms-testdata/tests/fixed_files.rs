//! The fixed root folder of the module `files` (`files.sample`): the records of the data file as objects of the type `Entry`, served by `rows` with the map of the module.

use fs_forms_testdata::{
    Anchor, Period, SampleBuilder, SampleCode, SampleSet, SampleSpec, SetWish, standard_fixed,
};
use fs_kernel_types::Zone;

const SOURCE: &str = "files.sample";
const FORM: &str = "rows@^1.0.0";
const TYPE: &str = "Entry";

/// name, kind, size, modified, type (the sample file `data/files-sample.toml`); a folder has no size.
const ENTRIES: [(&str, &str, Option<u64>, &str, &str); 8] = [
    (
        "Documents",
        "folder",
        None,
        "2026-12-10T18:20:00+01:00",
        "inode/directory",
    ),
    (
        "Pictures",
        "folder",
        None,
        "2026-12-08T09:41:00+01:00",
        "inode/directory",
    ),
    (
        "Music",
        "folder",
        None,
        "2026-11-29T20:15:00+01:00",
        "inode/directory",
    ),
    (
        "Notes.txt",
        "file",
        Some(2048),
        "2026-12-12T07:55:00+01:00",
        "text/plain",
    ),
    (
        "Budget 2027.ods",
        "file",
        Some(48213),
        "2026-12-11T16:30:00+01:00",
        "application/vnd.oasis.opendocument.spreadsheet",
    ),
    (
        "Holiday plan.pdf",
        "file",
        Some(1_310_720),
        "2026-12-03T12:05:00+01:00",
        "application/pdf",
    ),
    (
        "Cover photo.jpg",
        "file",
        Some(3_407_872),
        "2026-11-21T14:48:00+01:00",
        "image/jpeg",
    ),
    (
        "Garden club.url",
        "link",
        Some(112),
        "2026-11-02T10:00:00+01:00",
        "application/x-mswinurl",
    ),
];

fn spec(wish: SetWish) -> SampleSpec {
    SampleSpec {
        seed: 1,
        anchor: Anchor {
            period: Period::Month(2026, 12),
            zone: Zone::iana("Europe/Berlin").unwrap(),
        },
        sets: vec![wish],
        forbid: Vec::new(),
    }
}

fn set() -> SampleSet {
    SampleBuilder::new(spec(SetWish::new(FORM, TYPE, 0).fixed(SOURCE)))
        .build()
        .expect("builds")
}

#[test]
fn the_source_is_one_of_the_standard_ones() {
    let registry = standard_fixed();
    assert!(registry.names().contains(&SOURCE));
    let source = registry.get(SOURCE).expect("source");
    assert_eq!(source.data_type(), TYPE);
    assert_eq!(
        source.now(&Zone::iana("Europe/Berlin").unwrap()).unwrap(),
        None
    );
}

#[test]
fn eight_objects_with_the_exact_values_of_the_file() {
    let set = set();
    let slice = &set.slices[0];
    assert_eq!(slice.len, 8);
    let objects = &set.objects[slice.first..slice.first + slice.len];
    for (o, (name, kind, size, modified, media)) in objects.iter().zip(ENTRIES) {
        assert_eq!(o.envelope.name, name);
        let c = &o.content;
        assert_eq!(c["kind"].as_str(), Some(kind), "{name}");
        assert_eq!(
            c.get("size").and_then(serde_json::Value::as_u64),
            size,
            "{name}"
        );
        assert_eq!(c["modified"].as_str(), Some(modified), "{name}");
        assert_eq!(c["type"].as_str(), Some(media), "{name}");
        assert!(
            c.get("id").is_none() && c.get("state").is_none(),
            "{name}: nothing made up"
        );
    }
}

#[test]
fn the_declaration_is_the_map_of_the_module() {
    let set = set();
    let d = &set.declared[0];
    assert_eq!(d.data_type, TYPE);
    let map = |c: &str| d.map.iter().find(|(n, _)| n == c).map(|(_, f)| f.clone());
    assert_eq!(map("label"), Some(vec!["name".to_owned()]));
    assert_eq!(
        map("columns"),
        Some(vec![
            "kind".into(),
            "size".into(),
            "modified".into(),
            "type".into()
        ])
    );
    assert_eq!(map("state"), None, "no channel the data do not fill");
    let names: Vec<&str> = d.fields.iter().map(|(f, _)| f.as_str()).collect();
    assert_eq!(names, ["name", "kind", "size", "modified", "type"]);
}

#[test]
fn the_same_twice() {
    assert_eq!(set().render(), set().render());
}

#[test]
fn an_unknown_name_is_still_refused() {
    let err = SampleBuilder::new(spec(SetWish::new(FORM, TYPE, 0).fixed("files.nothing")))
        .build()
        .expect_err("refused");
    assert_eq!(err.code(), SampleCode::FixedUnknown);
}

#[test]
fn a_fixed_next_to_a_count_is_still_refused() {
    let err = SampleBuilder::new(spec(SetWish::new(FORM, TYPE, 3).fixed(SOURCE)))
        .build()
        .expect_err("refused");
    assert_eq!(err.code(), SampleCode::FixedConflict);
}
