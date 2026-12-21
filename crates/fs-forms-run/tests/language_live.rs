//! The language of the host's session follows `fs.shell.language` while a window is open: the value is WRITTEN to a settings store
//! (as the settings program does), the `Pace` tick (here with a fake clock, as the host's timer drives it) tells the observers
//! registered by the one registration `follow_all`, and the NEXT build reads the other language from the session surroundings.
//! A language without a file falls back along the chain to English: never a blank, never a bare key.
//!
//! One test body: the session surroundings are the process' own.

use std::sync::Arc;

use fs_components_render::follow_all;
use fs_forms_run::{session_locale, session_surroundings, words};
use fs_settings::{
    Catalog, Declares, LANGUAGE, MemoryStore, NoSystem, Pace, Place, ProgramName, Raw, Scope,
    Settings, SettingsStore, ShellSettings,
};

fn write(store: &MemoryStore, word: &str) {
    let owner =
        fs_settings::Owner::new(fs_settings::OwnerKind::Framework, LANGUAGE.0).expect("owner");
    store
        .write(
            &Scope::General,
            Place::Profile,
            0,
            &fs_settings::SettingKey::new(&owner, LANGUAGE.1).expect("key"),
            Some(&Raw::Str(word.to_owned())),
        )
        .expect("written");
}

/// A sentence of the host in the language the session has NOW (the build of a place does exactly this).
fn close_word() -> String {
    words(&session_locale()).plain("host-panel-close")
}

#[test]
fn a_changed_language_setting_shows_in_the_next_build() {
    let declared = ShellSettings::new(
        vec!["standard".to_owned()],
        "standard".to_owned(),
        Vec::new(),
        "standard".to_owned(),
    )
    .declarations()
    .expect("declarations");
    let store = MemoryStore::default();
    let settings = Settings::open(
        ProgramName::new("tasks").expect("program"),
        Catalog::of(declared).expect("catalog"),
        Arc::new(store.clone()),
        Arc::new(NoSystem),
    );
    let _follows = follow_all("", false, &settings, session_surroundings());
    let (mut pace, mut now) = (Pace::default(), 0_u64);
    pace.window_opened();
    let mut tick = |settings: &Settings| {
        now += 2 * Pace::DEFAULT_MS;
        pace.tick(now, settings);
    };

    // the start: the setting's default (English) has replaced the environment's language
    let english = close_word();
    assert!(!english.is_empty() && english != "host-panel-close");

    write(&store, "de");
    tick(&settings);
    let german = close_word();
    assert!(!german.is_empty() && german != "host-panel-close");
    assert_ne!(german, english, "the next build is in the other language");
    assert_eq!(session_locale().primary(), "de");

    // a language without a file (French here) falls back along the chain: English, not blank, not the key
    write(&store, "fr");
    tick(&settings);
    assert_eq!(session_locale().primary(), "fr");
    assert_eq!(close_word(), english);

    write(&store, "en");
    tick(&settings);
    assert_eq!(close_word(), english);
}
