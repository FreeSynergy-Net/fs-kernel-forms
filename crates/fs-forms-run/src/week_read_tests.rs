//! The first day of the week out of the settings: the person's choice reaches the locale of the window; nothing chosen leaves it.
//!
//! Pattern: none - tests.

use std::sync::Arc;

use fs_components_words::Locale;
use fs_settings::{
    Catalog, Declares, MemoryStore, NoSystem, Place, ProgramName, Raw, Scope, Settings,
    SettingsStore, ShellSettings, WEEK_START,
};

use super::*;

fn open(store: &MemoryStore, program: &str) -> Settings {
    let shell = ShellSettings::new(
        vec!["simple".to_owned()],
        "simple".to_owned(),
        vec!["simple".to_owned()],
        "simple".to_owned(),
    );
    let catalog = Catalog::of(shell.declarations().expect("declarations")).expect("catalog");
    Settings::open(
        ProgramName::new(program).expect("program"),
        catalog,
        Arc::new(store.clone()),
        Arc::new(NoSystem),
    )
}

fn put(store: &MemoryStore, scope: &Scope, word: &str) {
    let key = ShellSettings::key(WEEK_START).expect("key");
    store
        .write(
            scope,
            Place::Profile,
            0,
            &key,
            Some(&Raw::Str(word.to_owned())),
        )
        .expect("written");
}

fn german() -> Locale {
    Locale::parse("de").expect("locale")
}

#[test]
fn without_settings_the_locale_stays() {
    assert_eq!(with_week_of(&german(), None), german());
}

#[test]
fn nothing_chosen_is_the_region_week() {
    let store = MemoryStore::default();
    let settings = open(&store, "calendars");
    assert_eq!(week_start_of(Some(&settings)).as_deref(), Some("auto"));
    assert_eq!(with_week_of(&german(), Some(&settings)), german());
}

#[test]
fn the_chosen_day_is_hung_on_the_locale() {
    let store = MemoryStore::default();
    put(&store, &Scope::General, "sun");
    let settings = open(&store, "calendars");
    assert_eq!(
        with_week_of(&german(), Some(&settings)).as_str(),
        "de-u-fw-sun"
    );
}

#[test]
fn the_choice_of_a_program_beats_the_general_one() {
    let store = MemoryStore::default();
    put(&store, &Scope::General, "sun");
    put(
        &store,
        &Scope::Program(ProgramName::new("tasks").expect("program")),
        "mon",
    );
    assert_eq!(
        with_week_of(&german(), Some(&open(&store, "tasks"))).as_str(),
        "de-u-fw-mon"
    );
    assert_eq!(
        with_week_of(&german(), Some(&open(&store, "calendars"))).as_str(),
        "de-u-fw-sun"
    );
}

#[test]
fn the_week_is_no_function_of_the_language() {
    let store = MemoryStore::default();
    put(&store, &Scope::General, "sat");
    let settings = open(&store, "calendars");
    let english = Locale::parse("en-US").expect("locale");
    assert_eq!(
        with_week_of(&english, Some(&settings)).as_str(),
        "en-US-u-fw-sat"
    );
}
