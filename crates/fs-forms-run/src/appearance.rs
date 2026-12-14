//! The appearance a window is told to start with (`--color-scheme`): light or dark. `system` (the default of the starter) says
//! nothing, so the desktop decides. The word becomes the object here, once; nothing behind it parses it again.
//!
//! Pattern: Value Object (parse, don't validate) with a Strategy-free mapping to the toolkit's scheme.

use fs_components::blinc::theme::ColorScheme;

/// Light or dark.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Appearance {
    /// Light colours.
    Light,
    /// Dark colours.
    Dark,
}

impl Appearance {
    /// The words of the command line, for the help text and the error of a wrong `--color-scheme`.
    pub const WORDS: &'static str = "system, light, dark";

    /// Reads the word of `--color-scheme`: `Ok(None)` for `system` (the desktop decides).
    ///
    /// # Errors
    /// A message for a word that is none of [`Appearance::WORDS`].
    pub fn parse(word: &str) -> Result<Option<Self>, String> {
        match word.trim().to_ascii_lowercase().as_str() {
            "system" => Ok(None),
            "light" => Ok(Some(Self::Light)),
            "dark" => Ok(Some(Self::Dark)),
            _ => Err(format!(
                "--color-scheme wants one of {}, not {word}",
                Self::WORDS
            )),
        }
    }

    /// The scheme of the toolkit.
    #[must_use]
    pub fn scheme(self) -> ColorScheme {
        match self {
            Self::Light => ColorScheme::Light,
            Self::Dark => ColorScheme::Dark,
        }
    }
}
