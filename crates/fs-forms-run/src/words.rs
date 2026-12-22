//! The words of the host: `MessageFormat` 2 files in German and English (ADR 0057), picked by the language of the session.
//!
//! Pattern: Factory over embedded `.mf2` files; a language without a file comes in English. The sentences of the plan's own codes
//! (`bind-error-*`, `accepts-error-*`, `layout-error-*`) belong to their crates; a code without a sentence here is named inside a
//! general one (`host-notice-unknown`, `host-reason-unknown`), never alone (`codes_tests`).

use fs_components_mf2::{Mf2Texts, Source};
use fs_components_words::Locale;

/// The two language files; `fs_components_mf2::check_pairs(TEXTS)` must be empty (a test asserts it).
pub const TEXTS: &[Source] = &[
    Source {
        language: "en",
        text: include_str!("texts/en.mf2"),
    },
    Source {
        language: "de",
        text: include_str!("texts/de.mf2"),
    },
];

/// The words in `locale`.
#[must_use]
pub fn words(locale: &Locale) -> Mf2Texts {
    Mf2Texts::new(TEXTS, locale)
}

/// The ids of the word files that start with `prefix`: the ids ARE the data (a list of codes is "which ids exist"), the same in every
/// language because `check_pairs` makes the files twins; so the first file answers.
#[must_use]
pub(crate) fn ids_with_prefix(prefix: &str) -> Vec<&'static str> {
    TEXTS.first().map_or_else(Vec::new, |file| {
        file.text
            .lines()
            .filter_map(|line| line.split_once('=').map(|(id, _)| id.trim()))
            .filter(|id| id.starts_with(prefix))
            .collect()
    })
}

/// The language of this session: the first language of the session's surroundings (the environment only gives the start value, a
/// changed `fs.shell.language` replaces it, see [`crate::session_surroundings`]), read at EACH call; no caller keeps it.
#[must_use]
pub fn session_locale() -> Locale {
    crate::session_language::locale_of(&crate::session_surroundings().current())
}

/// The language the environment gives at the start: `LC_ALL`, `LC_MESSAGES`, `LANG` in this order, else English.
#[must_use]
pub fn environment_locale() -> Locale {
    ["LC_ALL", "LC_MESSAGES", "LANG"]
        .iter()
        .filter_map(|name| std::env::var(name).ok())
        .find_map(|value| Locale::from_posix(&value))
        .unwrap_or_else(Locale::english)
}
