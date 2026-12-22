//! The fixed captures of the module `capture` (`capture.sample`): eight records of the type `Capture`, served by `tiles`.

use fs_forms_testdata::{
    Anchor, Period, SampleBuilder, SampleCode, SampleSet, SampleSpec, SetWish, standard_fixed,
};
use fs_kernel_types::Zone;

const SOURCE: &str = "capture.sample";
const FORM: &str = "tiles@^1.1.0";

/// title, kind, time, nr, `app_name`, width, height.
const CAPTURES: [(&str, &str, &str, &str, &str, &str, &str); 8] = [
    (
        "Invoice March, PDF viewer",
        "window",
        "2026-11-04T09:12:00+01:00",
        "1",
        "Document Viewer",
        "1280",
        "800",
    ),
    (
        "Team calendar, week 47",
        "window",
        "2026-11-17T08:30:00+01:00",
        "2",
        "Calendar",
        "1440",
        "900",
    ),
    (
        "Error dialog on save",
        "window",
        "2026-11-19T14:05:00+01:00",
        "3",
        "Text Editor",
        "640",
        "360",
    ),
    (
        "Whole screen, desktop",
        "screen",
        "2026-11-21T18:40:00+01:00",
        "4",
        "Desktop",
        "2560",
        "1440",
    ),
    (
        "Settings, network tab",
        "window",
        "2026-11-24T10:22:00+01:00",
        "5",
        "Settings",
        "1024",
        "768",
    ),
    (
        "Budget sheet, December",
        "window",
        "2026-11-28T16:47:00+01:00",
        "6",
        "Spreadsheet",
        "1600",
        "1000",
    ),
    (
        "Photo gallery, holiday",
        "region",
        "2026-12-02T11:15:00+01:00",
        "7",
        "Image Gallery",
        "900",
        "600",
    ),
    (
        "Terminal, build log",
        "window",
        "2026-12-09T20:03:00+01:00",
        "8",
        "Terminal",
        "1100",
        "700",
    ),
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

fn set() -> SampleSet {
    SampleBuilder::new(spec(SetWish::new(FORM, "Capture", 0).fixed(SOURCE)))
        .build()
        .expect("builds")
}

#[test]
fn the_source_is_one_of_the_standard_ones() {
    let registry = standard_fixed();
    assert!(registry.names().contains(&SOURCE));
    let source = registry.get(SOURCE).expect("source");
    assert_eq!(source.data_type(), "Capture");
    assert_eq!(
        source.now(&Zone::iana("Europe/Berlin").unwrap()).unwrap(),
        None
    );
}

#[test]
fn eight_records_with_the_exact_values_of_the_file() {
    let set = set();
    let slice = &set.slices[0];
    assert_eq!(slice.len, 8);
    let objects = &set.objects[slice.first..slice.first + slice.len];
    for (o, (title, kind, time, nr, app, w, h)) in objects.iter().zip(CAPTURES) {
        assert_eq!(o.envelope.name, title);
        let c = &o.content;
        let text = |k: &str| match &c[k] {
            serde_json::Value::String(s) => s.clone(),
            v => v.to_string(),
        };
        assert_eq!(
            [
                text("kind"),
                text("time"),
                text("nr"),
                text("app_name"),
                text("width"),
                text("height")
            ],
            [kind, time, nr, app, w, h],
            "{title}"
        );
        assert!(c.get("file").is_none(), "no picture");
    }
}

#[test]
fn the_declaration_is_the_map_of_the_module() {
    let set = set();
    let d = &set.declared[0];
    assert_eq!(d.data_type, "Capture");
    let map = |c: &str| d.map.iter().find(|(n, _)| n == c).map(|(_, f)| f.clone());
    assert_eq!(map("label"), Some(vec!["title".to_owned()]));
    assert_eq!(map("preview"), Some(vec!["file".to_owned()]));
    assert_eq!(map("kind"), Some(vec!["kind".to_owned()]));
    assert_eq!(map("time"), Some(vec!["time".to_owned()]));
    assert_eq!(map("order"), Some(vec!["nr".to_owned()]));
    assert_eq!(
        map("facts"),
        Some(vec!["app_name".into(), "width".into(), "height".into()])
    );
}

#[test]
fn the_same_twice() {
    assert_eq!(set().render(), set().render());
}

#[test]
fn an_unknown_name_is_still_refused() {
    let err = SampleBuilder::new(spec(
        SetWish::new(FORM, "Capture", 0).fixed("capture.nothing"),
    ))
    .build()
    .expect_err("refused");
    assert_eq!(err.code(), SampleCode::FixedUnknown);
}

#[test]
fn a_fixed_next_to_a_count_is_still_refused() {
    let err = SampleBuilder::new(spec(SetWish::new(FORM, "Capture", 3).fixed(SOURCE)))
        .build()
        .expect_err("refused");
    assert_eq!(err.code(), SampleCode::FixedConflict);
}
