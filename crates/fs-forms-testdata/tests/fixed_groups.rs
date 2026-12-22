//! The fixed groups of the module `group` (`groups.sample`): the records of the data file as objects of the type `Group`, served by `rows` with the map of the module.

use fs_forms_testdata::{
    Anchor, Period, SampleBuilder, SampleCode, SampleSet, SampleSpec, SetWish, standard_fixed,
};
use fs_kernel_types::Zone;

const SOURCE: &str = "groups.sample";
const FORM: &str = "rows@^1.0.0";
const TYPE: &str = "Group";

/// name, kind, members (the sample file `data/groups-sample.toml`).
const GROUPS: [(&str, &str, u64); 6] = [
    ("Neighbourhood garden", "Team", 12),
    ("Family", "Family", 5),
    ("Village choir", "Club", 23),
    ("Repair cafe", "Team", 8),
    ("Book circle", "Club", 7),
    ("Board of the association", "Committee", 4),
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
fn six_objects_with_the_exact_values_of_the_file() {
    let set = set();
    let slice = &set.slices[0];
    assert_eq!(slice.len, 6);
    let objects = &set.objects[slice.first..slice.first + slice.len];
    for (o, (name, kind, members)) in objects.iter().zip(GROUPS) {
        assert_eq!(o.envelope.name, name);
        assert_eq!(o.content["kind"].as_str(), Some(kind));
        assert_eq!(o.content["members"].as_u64(), Some(members), "{name}");
        assert_eq!(
            o.content.as_object().expect("object").len(),
            3,
            "{name}: only the three fields"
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
    assert_eq!(map("columns"), Some(vec!["kind".into(), "members".into()]));
    assert_eq!(map("state"), None, "no channel the data do not fill");
    let names: Vec<&str> = d.fields.iter().map(|(f, _)| f.as_str()).collect();
    assert_eq!(names, ["name", "kind", "members"]);
}

#[test]
fn the_same_twice() {
    assert_eq!(set().render(), set().render());
}

#[test]
fn an_unknown_name_is_still_refused() {
    let err = SampleBuilder::new(spec(SetWish::new(FORM, TYPE, 0).fixed("groups.nothing")))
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
