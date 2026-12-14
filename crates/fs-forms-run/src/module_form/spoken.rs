//! The page of a module form as the person reads it: every word id already said.
//!
//! Pattern: Value Object (made by `ModuleFormSession::spoken`, drawn by every surface of the form; a surface never says a word itself).

/// The title, the lines and the two buttons of a module form, in the language of the window.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SpokenPage {
    /// The title (also the title of the window).
    pub title: String,
    /// The rows (`label: value`) and the refusal of the last confirm, one line each.
    pub lines: Vec<String>,
    /// The word of the Confirm button.
    pub confirm: String,
    /// The word of the Cancel button.
    pub cancel: String,
}
