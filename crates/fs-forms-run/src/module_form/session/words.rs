//! The words of the page of a session: its title, the explaining sentence and the lines of the body.
//!
//! Pattern: Facade over `ModuleSaid` (the one place the words are said); part of the session (child module of `session`).

use fs_components_mf2::Mf2Texts;
use fs_components_words::{Locale, TextId};

use super::{ModuleFormSession, lock};

impl ModuleFormSession {
    /// The title of the window: the text of the module for its create command, else the shared "Set up"; never the raw id.
    #[must_use]
    pub fn title_text(&self, texts: &Mf2Texts, locale: &Locale) -> String {
        self.said
            .title(texts, locale, &TextId::new(lock(&self.page).title.as_str()))
    }

    /// The explaining sentence of the form, `None` when the module brings none (nothing is shown then).
    #[must_use]
    pub fn explaining_text(&self, texts: &Mf2Texts, locale: &Locale) -> Option<String> {
        self.said
            .explaining(texts, locale, &TextId::new(lock(&self.page).title.as_str()))
    }

    /// The lines of the page body: each row as `label: value`, then the refusal of the last confirm as its sentence.
    #[must_use]
    pub fn lines(&self, texts: &Mf2Texts, locale: &Locale) -> Vec<String> {
        let page = self.page();
        page.rows
            .iter()
            .map(|r| {
                format!(
                    "{}: {}",
                    self.said
                        .say_or_id(texts, locale, &TextId::new(r.label.as_str())),
                    r.value
                )
            })
            .chain(
                page.notice
                    .iter()
                    .map(|c| self.said.refusal(texts, locale, &c.code)),
            )
            .collect()
    }
}
