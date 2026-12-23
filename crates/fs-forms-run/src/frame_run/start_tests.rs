//! The start child of a `tabs` frame whose children are places, decided once at the mount from the `active` attribute: a child name,
//! or the key of a setting of the program. Covered: a valid choice, the fallbacks and their notices, a missing setting, a key of
//! another program (M1), a notice that never holds a stored value (M2), a setting that is no choice (M3), no write on a switch, no
//! follow of a changed setting.
//!
//! Pattern: none (tests; the real frame over a real `Settings` on a store that counts what is written).

use std::sync::atomic::Ordering;

use fs_forms_layout::AttrValue;
use fs_settings::{Kind, Place, ProgramName, Raw, Scope, SettingKey, SettingsStore as _};

use super::settings_double::{KEY, Program, program};
use super::start_choice::{ACTIVE_UNKNOWN, start};
use super::views_harness::Views;
use crate::view::Coded;

fn choice(keys: &[&str]) -> Kind {
    Kind::Choice {
        keys: keys.iter().map(|k| (*k).to_owned()).collect(),
    }
}

fn names(list: &[&str]) -> Vec<String> {
    list.iter().map(|n| (*n).to_owned()).collect()
}

fn setting(key: &str) -> AttrValue {
    AttrValue::Setting(key.to_owned())
}

/// The views of the harness with the program's settings and the attribute `active`.
fn views(settings: Option<&Program>, active: Option<AttrValue>) -> Views {
    let mut v = Views::new();
    v.ctx.program_settings = settings.map(|p| p.settings.clone());
    v.active = active;
    v
}

fn causes(notices: &[Coded]) -> Vec<String> {
    notices
        .iter()
        .map(|c| {
            c.params
                .iter()
                .find(|(k, _)| k == "cause")
                .map(|(_, v)| v.clone())
                .unwrap_or_default()
        })
        .collect()
}

#[test]
fn a_setting_that_names_a_child_opens_that_child() {
    for (stored, open) in [("list", "list"), ("board", "board")] {
        let program = program(choice(&["board", "list"]), Some(stored));
        let v = views(Some(&program), Some(setting(KEY)));
        assert_eq!(v.draw(), [open], "{stored}");
        assert_eq!(v.mounted().start_notices(), Vec::<Coded>::new());
    }
}

#[test]
fn an_unset_setting_opens_its_declared_default_without_a_word() {
    let program = program(choice(&["board", "list"]), None);
    let v = views(Some(&program), Some(setting(KEY)));
    assert_eq!(v.draw(), ["board"]);
    assert_eq!(v.mounted().start_notices(), Vec::<Coded>::new());
}

#[test]
fn a_value_no_child_has_falls_back_to_the_default_then_says_so() {
    // `gantt` is a choice of the setting but no child of the frame: the default `board` is open, and it is said
    let program = program(choice(&["board", "list", "gantt"]), Some("gantt"));
    let v = views(Some(&program), Some(setting(KEY)));
    assert_eq!(v.draw(), ["board"]);
    let said = v.mounted().start_notices();
    assert_eq!(causes(&said), ["value-unknown"]);
    // the value is named: it is one of the choices the setting declares
    assert!(
        said[0]
            .params
            .iter()
            .any(|(k, val)| k == "value" && val == "gantt")
    );
}

#[test]
fn no_child_for_the_value_nor_the_default_opens_the_first_child_with_two_notices() {
    let program = program(choice(&["board", "list", "table"]), Some("table"));
    let mut v = views(Some(&program), Some(setting(KEY)));
    // only the child `list` stands in the frame
    v.children.remove(0);
    assert_eq!(v.draw(), ["list"]);
    assert_eq!(
        causes(&v.mounted().start_notices()),
        ["value-unknown", "default-unknown"]
    );
}

#[test]
fn a_missing_setting_opens_the_first_child_with_a_notice_and_never_panics() {
    let none = views(None, Some(setting(KEY)));
    assert_eq!(none.draw(), ["board"]);
    assert_eq!(causes(&none.mounted().start_notices()), ["no-settings"]);
    // the program does not declare the key at all
    let program = program(choice(&["board", "list"]), None);
    let undeclared = views(Some(&program), Some(setting("program.tasks.other")));
    assert_eq!(undeclared.draw(), ["board"]);
    assert_eq!(
        causes(&undeclared.mounted().start_notices()),
        ["undeclared"]
    );
}

#[test]
fn m1_a_key_of_another_program_is_not_read() {
    // the program `other` declares and stores a view; the window of `tasks` must not read it
    let program = program(choice(&["board", "list"]), Some("list"));
    for key in [
        "program.other.start-view",
        "fs.shell.language",
        "program.tasksx.start-view",
    ] {
        let v = views(Some(&program), Some(setting(key)));
        assert_eq!(v.draw(), ["board"], "{key}");
        let said = v.mounted().start_notices();
        assert_eq!(causes(&said), ["foreign-key"], "{key}");
        assert!(
            said[0]
                .params
                .iter()
                .any(|(k, val)| k == "key" && val == key)
        );
    }
}

#[test]
fn m3_a_setting_that_is_no_choice_cannot_drive_active() {
    let program = program(Kind::Text { max_chars: 40 }, Some("list"));
    let v = views(Some(&program), Some(setting(KEY)));
    assert_eq!(v.draw(), ["board"]);
    assert_eq!(causes(&v.mounted().start_notices()), ["not-a-choice"]);
}

#[test]
fn m2_the_notice_names_the_frame_and_the_key_never_a_stored_value() {
    // a nasty stored value: the settings refuse it (not a declared choice) and the default stands; no notice may carry it
    let nasty = "</b>'; DROP TABLE tasks; -- {$secret}";
    let program = program(choice(&["board", "list"]), Some(nasty));
    let mut v = views(Some(&program), Some(setting(KEY)));
    // no child is named `board` so that the notice is raised
    v.children.remove(0);
    let said = v.mounted().start_notices();
    assert_ne!(said, Vec::<Coded>::new());
    for c in &said {
        assert_eq!(c.code, ACTIVE_UNKNOWN);
        assert!(
            c.params
                .iter()
                .any(|(k, val)| k == "frame" && !val.is_empty())
        );
        assert!(c.params.iter().any(|(k, val)| k == "key" && val == KEY));
        assert!(
            c.params
                .iter()
                .all(|(_, val)| !val.contains("DROP") && !val.contains("secret")),
            "{c:?}"
        );
    }
    // and the words shown to the person
    let texts = crate::words::words(&fs_components_words::Locale::english());
    for c in &said {
        let line = crate::parts::line(&texts, c);
        assert!(line.contains(KEY) && !line.contains("DROP"), "{line}");
    }
}

#[test]
fn a_plain_name_in_active_opens_that_child_and_an_unknown_one_is_said() {
    let list = views(None, Some(AttrValue::Text("list".into())));
    assert_eq!(list.draw(), ["list"]);
    let gone = views(None, Some(AttrValue::Text("gantt".into())));
    assert_eq!(gone.draw(), ["board"]);
    assert_eq!(causes(&gone.mounted().start_notices()), ["name-unknown"]);
}

#[test]
fn switching_the_view_writes_nothing() {
    let program = program(choice(&["board", "list"]), Some("board"));
    let v = views(Some(&program), Some(setting(KEY)));
    assert_eq!(v.draw(), ["board"]);
    let names = v.mounted().names().expect("names");
    names.choose(Some("list"));
    assert_eq!(v.draw(), ["list"]);
    names.choose(Some("board"));
    assert_eq!(v.draw(), ["board"]);
    assert_eq!(program.store.writes.load(Ordering::SeqCst), 0);
    // the double is not a stub: a write to it is refused and counted
    let key = SettingKey::parse(KEY).expect("key");
    assert!(
        program
            .store
            .write(
                &Scope::General,
                Place::Profile,
                0,
                &key,
                Some(&Raw::Str("list".into()))
            )
            .is_err()
    );
    assert_eq!(program.store.writes.load(Ordering::SeqCst), 1);
}

#[test]
fn a_setting_that_changes_while_the_window_is_open_is_not_followed() {
    let program = program(choice(&["board", "list"]), Some("board"));
    let v = views(Some(&program), Some(setting(KEY)));
    assert_eq!(v.draw(), ["board"]);
    // the person changes the setting elsewhere; the window asks the settings to read again
    let name = ProgramName::new("tasks").expect("program");
    let key = SettingKey::parse(KEY).expect("key");
    program
        .store
        .inner
        .write(
            &Scope::Program(name),
            Place::Profile,
            0,
            &key,
            Some(&Raw::Str("list".into())),
        )
        .expect("changed");
    assert!(
        !program.settings.refresh().is_empty(),
        "the settings did see the change"
    );
    assert_eq!(
        v.draw(),
        ["board"],
        "a window that was never switched stays on its start child"
    );
    // a switched window stays on its own choice as well
    v.mounted().names().expect("names").choose(Some("board"));
    assert_eq!(v.draw(), ["board"]);
    // the next window opens on the new value
    let next = views(Some(&program), Some(setting(KEY)));
    assert_eq!(next.draw(), ["list"]);
}

#[test]
fn a_key_of_this_program_with_a_bad_shape_is_key_invalid_not_foreign() {
    let program = program(choice(&["board", "list"]), Some("list"));
    for key in ["program.tasks.Bad Key", "program.tasks."] {
        let v = views(Some(&program), Some(setting(key)));
        assert_eq!(v.draw(), ["board"], "{key}");
        assert_eq!(
            causes(&v.mounted().start_notices()),
            ["key-invalid"],
            "{key}"
        );
    }
}

#[test]
fn a_stored_value_that_is_no_choice_is_never_named() {
    // `gantt` is not one of the choices of the setting: whatever the settings hand back, the notice must not carry a `value`
    let program = program(choice(&["board", "list"]), Some("gantt"));
    let mut v = views(Some(&program), Some(setting(KEY)));
    // no child is named `board`, so the default does not open either and the notices are raised
    v.children.remove(0);
    let said = v.mounted().start_notices();
    assert_ne!(said, Vec::<Coded>::new());
    for c in &said {
        assert!(
            c.params
                .iter()
                .all(|(k, val)| k != "value" || val != "gantt"),
            "{c:?}"
        );
    }
}

#[test]
fn the_pure_decision_without_an_attribute_says_nothing() {
    assert_eq!(
        start("frame:x", None, None, &names(&["board"])),
        super::start_choice::Start::default()
    );
}
