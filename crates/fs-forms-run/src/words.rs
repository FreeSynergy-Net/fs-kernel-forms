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
    TEXTS
        .first()
        .map_or_else(Vec::new, |file| ids_in(file.text, prefix))
}

/// The ids in `text` that start with `prefix`. An id line starts in the first column; a continuation line of a text that spans several lines
/// starts with white space (and may hold an `=` of its own), a comment starts with `#`: neither is an id.
fn ids_in<'a>(text: &'a str, prefix: &str) -> Vec<&'a str> {
    text.lines()
        .filter(|line| !line.starts_with(char::is_whitespace) && !line.starts_with('#'))
        .filter_map(|line| line.split_once('=').map(|(id, _)| id.trim()))
        .filter(|id| id.starts_with(prefix))
        .collect()
}

/// The id of the placeholder (hint) word that belongs to the word `key` of an action: `{key}-placeholder`. The one place that spells the rule.
#[must_use]
pub(crate) fn placeholder_id(key: &str) -> String {
    format!("{key}-placeholder")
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

#[cfg(test)]
mod tests {
    use super::ids_in;

    #[test]
    fn a_continuation_line_with_an_equals_sign_is_no_id() {
        let text = "# a comment = with a sign\nhost-one = One\nhost-two =\n  .input {$count :number}\n  .match $count one {{host-fake = x}} * {{many}}\nother = Other\n";
        assert_eq!(ids_in(text, "host-"), ["host-one", "host-two"]);
        assert_eq!(ids_in(text, "other"), ["other"]);
        assert_eq!(ids_in(text, "host-fake"), Vec::<&str>::new());
    }

    #[test]
    fn the_placeholder_of_a_word_is_the_word_and_a_suffix() {
        assert_eq!(super::placeholder_id("save"), "save-placeholder");
    }

    #[test]
    fn the_real_files_name_their_ids() {
        let ids = super::ids_with_prefix("host-error-");
        assert!(ids.contains(&"host-error-no-socket"));
        assert!(ids.iter().all(|id| id.starts_with("host-error-")));
    }
}
