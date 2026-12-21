//! The language of the host's window session: ONE `SessionSurroundings` the language setting replaces whole.
//!
//! Pattern: Context Object holder (`fs_components_render::SessionSurroundings`) — the environment (`LC_ALL`, `LC_MESSAGES`,
//! `LANG`) is only the START value; `LanguageFollows` (registered with the look followers by `LookFollow`) replaces the languages
//! when `fs.shell.language` changes, and every place that builds reads [`session_surroundings`] again at the build.
//! Region formats (dates, numbers, first weekday) are another axis (`look.format`), never derived from the language.

use std::sync::OnceLock;

use fs_components_render::SessionSurroundings;
use fs_components_words::Locale;
use fs_types::variants::{LanguageChain, Surroundings};
use fs_types::{BasicValue, Language};

/// The surroundings of this session; made on first use from the environment.
#[must_use]
pub fn session_surroundings() -> &'static SessionSurroundings {
    static SESSION: OnceLock<SessionSurroundings> = OnceLock::new();
    SESSION
        .get_or_init(|| SessionSurroundings::new(start_chain(&crate::words::environment_locale())))
}

/// A session that starts in `locale` (a fixed language for a picture, a test or a host that knows better than the environment).
#[must_use]
pub fn start_surroundings(locale: &Locale) -> SessionSurroundings {
    SessionSurroundings::new(start_chain(locale))
}

/// The wanted language, then English.
fn start_chain(locale: &Locale) -> LanguageChain {
    let wanted = locale
        .language()
        .into_iter()
        .chain(Language::parse("en").ok());
    LanguageChain::new(wanted.collect())
}

/// The language the words are asked in: the first of the chain. A tag the older `Locale` refuses falls to English.
pub(crate) fn locale_of(around: &Surroundings) -> Locale {
    Locale::parse(&around.languages().first().canonical()).unwrap_or_else(|_| Locale::english())
}
