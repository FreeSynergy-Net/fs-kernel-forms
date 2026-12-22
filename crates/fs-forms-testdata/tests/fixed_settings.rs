//! The fixed settings of the module `setting` (`settings.sample`): the records of the data file as objects of the type `Setting`, served by `rows` with the map of the module.

use fs_forms_testdata::{
    Anchor, Period, SampleBuilder, SampleCode, SampleSet, SampleSpec, SetWish, standard_fixed,
};
use fs_kernel_types::Zone;

const SOURCE: &str = "settings.sample";
const FORM: &str = "rows@^1.0.0";
const TYPE: &str = "Setting";

/// label, group, key, value (the sample file `data/settings-sample.toml`).
const SETTINGS: [(&str, &str, &str, &str); 10] = [
    ("Language", "Language", "desktop.language", "English"),
    (
        "Time zone",
        "Language",
        "desktop.time-zone",
        "Europe/Berlin",
    ),
    (
        "Date format",
        "Language",
        "desktop.date-format",
        "Day.Month.Year",
    ),
    (
        "First day of the week",
        "Language",
        "desktop.week-start",
        "Monday",
    ),
    ("Theme", "Look", "desktop.theme", "Dark"),
    ("Font size", "Look", "desktop.font-size", "14"),
    ("Sound volume", "System", "desktop.sound-volume", "60"),
    (
        "Notifications",
        "System",
        "desktop.notifications",
        "Only from people",
    ),
    (
        "Open links in",
        "Open",
        "desktop.open-links",
        "The same window",
    ),
    (
        "Save automatically",
        "System",
        "desktop.autosave",
        "Every 5 minutes",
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
fn ten_objects_with_the_exact_values_of_the_file() {
    let set = set();
    let slice = &set.slices[0];
    assert_eq!(slice.len, 10);
    let objects = &set.objects[slice.first..slice.first + slice.len];
    for (o, (label, group, key, value)) in objects.iter().zip(SETTINGS) {
        assert_eq!(o.envelope.name, label);
        let text = |k: &str| o.content[k].as_str().unwrap_or_default().to_owned();
        assert_eq!(
            [text("label"), text("group"), text("key"), text("value")],
            [label, group, key, value]
        );
        assert_eq!(
            o.content.as_object().expect("object").len(),
            4,
            "{label}: only the four fields"
        );
    }
}

#[test]
fn the_declaration_is_the_map_of_the_module() {
    let set = set();
    let d = &set.declared[0];
    assert_eq!(d.data_type, TYPE);
    let map = |c: &str| d.map.iter().find(|(n, _)| n == c).map(|(_, f)| f.clone());
    assert_eq!(map("label"), Some(vec!["label".to_owned()]));
    assert_eq!(
        map("columns"),
        Some(vec!["group".into(), "key".into(), "value".into()])
    );
    assert_eq!(map("state"), None, "no channel the data do not fill");
    assert_eq!(map("layer"), None, "no channel the data do not fill");
    let names: Vec<&str> = d.fields.iter().map(|(f, _)| f.as_str()).collect();
    assert_eq!(names, ["label", "group", "key", "value"]);
}

#[test]
fn the_same_twice() {
    assert_eq!(set().render(), set().render());
}

#[test]
fn an_unknown_name_is_still_refused() {
    let err = SampleBuilder::new(spec(SetWish::new(FORM, TYPE, 0).fixed("settings.nothing")))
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
