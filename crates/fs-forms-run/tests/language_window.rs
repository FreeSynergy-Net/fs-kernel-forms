//! An OPEN window changes language live: `fs.shell.language` is written to a settings store (as the settings program does), the fake
//! `Pace` tick tells the observers of the one registration, and the NEXT build of the window words its title, its menus and its
//! status line in the other language. A language without a file falls back to English: never a blank, never a bare key.
//!
//! Pattern: Specification over a window object without a window of the system (the shell builds, nothing is drawn).
//! One test body: the session surroundings are the process' own.

use std::sync::Arc;

use fs_components_app::{AppWidget, Menu, Status};
use fs_components_render::{ensure_context_state, follow_all, init_host_theme};
use fs_components_words::Locale;
use fs_forms_run::{
    Blocks, FileLink, View, app_hosted, compose, session_locale, session_surroundings, words,
};
use fs_settings::{
    Catalog, Declares, LANGUAGE, MemoryStore, NoSystem, Pace, Place, ProgramName, Raw, Scope,
    Settings, SettingsStore, ShellSettings,
};

const FORMS: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../forms");
const CALENDARS: &str = "net.freesynergy.Calendars";

fn month() -> View {
    FileLink::new(format!("{FORMS}/calendar"), "en".to_owned())
        .load(CALENDARS, "calendar")
        .expect("month")
        .view
}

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

/// What the window words itself: the title of the program, the titles of its menus, the status line.
fn worded(app: &AppWidget) -> (String, Vec<String>, String) {
    // the build is what the hook of the window runs at (what a drawing does); the element itself is not looked at
    drop(app.build(800.0, 600.0));
    app.with_shell(|s| {
        let status = match s.status() {
            Some(Status::Info(t) | Status::Problem(t)) => t.clone(),
            _ => String::new(),
        };
        (
            s.title().to_owned(),
            s.menus().iter().map(|m: &Menu| m.label.clone()).collect(),
            status,
        )
    })
}

#[test]
fn an_open_window_follows_a_changed_language_setting() {
    init_host_theme();
    ensure_context_state();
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
        ProgramName::new("calendars").expect("program"),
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

    // the window opens in English (the setting's default is the session's language now)
    let (locale, mut view) = (Locale::english(), month());
    view.title = String::new();
    let comp = compose(&view, &Blocks::standard());
    let app = app_hosted(&words(&locale), &locale, &view, &comp, None).expect("window");
    let english = worded(&app);
    assert!(!english.0.is_empty() && english.1.last().is_some_and(|m| m == "Help"));

    // the setting changes, the next build is in German
    write(&store, "de");
    tick(&settings);
    assert_eq!(session_locale().primary(), "de");
    let german = worded(&app);
    assert_ne!(german.0, english.0, "the title");
    assert_ne!(german.1, english.1, "the menus: {:?}", german.1);
    assert_ne!(german.2, english.2, "the status line");
    assert_eq!(german.1.len(), english.1.len());

    // a language without a file falls back to English: nothing blank, no bare key
    write(&store, "fr");
    tick(&settings);
    let french = worded(&app);
    assert_eq!(french, english);
    assert!(
        french
            .1
            .iter()
            .chain([&french.0, &french.2])
            .all(|w| !w.is_empty() && !w.starts_with("host-"))
    );
}
