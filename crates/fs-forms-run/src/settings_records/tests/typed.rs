//! The editors of a setting the module lists no choices for: by the value kind the module states, never guessed.
//!
//! Pattern: Specification over Test Doubles (the settings module of `tests/settings_module`).

use super::*;

/// The one field the question of `key` asks.
fn typed_field(key: &str) -> Result<fs_components_core::ask::AskField, String> {
    let host = Host::default();
    let (view, records) = page(SettingsReach::everything(), &host);
    let ask = gate(&view, &records)
        .ask_of(Gesture::new("activate"), Some(key))
        .map_err(|r| r.code)?
        .expect("a dialog");
    match ask.items.into_iter().next() {
        Some(AskItem::Field(f)) => Ok(f),
        other => panic!("one field: {other:?}"),
    }
}

#[test]
fn a_yes_no_setting_gets_a_yes_no_editor_with_its_value() {
    let f = typed_field("program.tasks.confirm-delete").expect("an editor");
    assert_eq!(f.kind, AskKind::Flag);
    assert_eq!(f.values, [WriteValue::Text("true".to_owned())]);
}

#[test]
fn a_number_setting_gets_a_number_editor_with_the_bounds_of_the_module() {
    let f = typed_field("fs.shell.page-size").expect("an editor");
    assert_eq!(f.kind, AskKind::Integer);
    assert_eq!((f.min, f.max), (Some(5.0), Some(100.0)));
}

#[test]
fn a_time_zone_is_a_line_of_text_the_module_checks() {
    let f = typed_field("fs.shell.time-zone").expect("an editor");
    assert_eq!(f.kind, AskKind::Text);
    assert_eq!(f.values, [WriteValue::Text("Europe/Berlin".to_owned())]);
}

#[test]
fn a_value_kind_nobody_knows_gets_no_editor_never_a_guessed_one() {
    assert_eq!(
        typed_field("fs.shell.odd").expect_err("no editor"),
        "settings-not-changeable-yet"
    );
    assert_eq!(
        typed_field("module.nothing.here").expect_err("no row"),
        "locked",
        "a key that is no row of the page is never asked"
    );
}
