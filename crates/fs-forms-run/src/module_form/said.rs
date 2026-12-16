//! The words of a module form page: the host's words first, the words of the SERVING module second (its text objects, the same lookup
//! the command labels of the menus use), and never a raw id: a title nobody says is the shared host text `module-form-title` ("Set up").
//! Nothing is copied from a module: the page holds word ids, this says them.
//!
//! Pattern: Chain of Responsibility (host words, module words, shared fallback); the explaining sentence is a Tolerant Reader (absent = none).

use std::sync::Arc;

use fs_components_mf2::Mf2Texts;
use fs_components_words::{Args, Locale, TextId, Words};

use crate::module_words::ModuleWords;

/// The shared text (a name object of the host's texts) a title falls back to when neither host nor module says it.
pub(crate) const TITLE_FALLBACK: &str = "module-form-title";
/// The host's sentence for a refusal code is this and the code.
const REASON_PREFIX: &str = "host-reason-";
/// The shared text for a refusal code nobody has a sentence for.
const REASON_FALLBACK: &str = "host-reason-unknown";
/// What is appended to the key of the title for the explaining sentence of the form (a module that brings none shows none).
/// The one place the name is decided: wiring the exact key the module brings is a change of this constant.
pub(crate) const EXPLAIN_SUFFIX: &str = ".explain";

/// Says the ids of a module form page.
#[derive(Clone, Default)]
pub struct ModuleSaid {
    module: Option<Arc<dyn ModuleWords>>,
}

impl std::fmt::Debug for ModuleSaid {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ModuleSaid")
            .field("module", &self.module.is_some())
            .finish()
    }
}

impl ModuleSaid {
    /// Over the words the serving module brings (`None` = it brings none).
    #[must_use]
    pub fn new(module: Option<Arc<dyn ModuleWords>>) -> Self {
        Self { module }
    }

    /// The sentence of `id`: the host's, else the module's; `None` when nobody says it (never the id itself).
    #[must_use]
    pub fn say(&self, texts: &Mf2Texts, locale: &Locale, id: &TextId) -> Option<String> {
        let host = texts.say(id, &Args::new());
        if host.is_found() {
            return Some(host.text().to_owned());
        }
        let said = self
            .module
            .as_ref()?
            .in_locale(locale)
            .say(id, &Args::new());
        said.is_found().then(|| said.text().to_owned())
    }

    /// The sentence of `id`, or the id itself (a visible gap) for a row label that nobody says.
    #[must_use]
    pub fn say_or_id(&self, texts: &Mf2Texts, locale: &Locale, id: &TextId) -> String {
        self.say(texts, locale, id)
            .unwrap_or_else(|| id.as_str().to_owned())
    }

    /// The sentence of the refusal `code`: the host's, else the module's, else the shared fallback; never a bare text id.
    #[must_use]
    pub fn refusal(&self, texts: &Mf2Texts, locale: &Locale, code: &str) -> String {
        let own = TextId::new(format!("{REASON_PREFIX}{code}"));
        self.say(texts, locale, &own)
            .or_else(|| self.say(texts, locale, &TextId::new(code)))
            .unwrap_or_else(|| {
                let args = Args::new().text("code", code);
                texts
                    .say(&TextId::new(REASON_FALLBACK), &args)
                    .text()
                    .to_owned()
            })
    }

    /// The title: the text of the command, else the shared "Set up".
    #[must_use]
    pub fn title(&self, texts: &Mf2Texts, locale: &Locale, id: &TextId) -> String {
        self.say(texts, locale, id)
            .unwrap_or_else(|| texts.plain(TITLE_FALLBACK))
    }

    /// The explaining sentence of the form, read by the key of the title plus [`EXPLAIN_SUFFIX`]; `None` = nothing is shown.
    #[must_use]
    pub fn explaining(&self, texts: &Mf2Texts, locale: &Locale, title: &TextId) -> Option<String> {
        self.say(
            texts,
            locale,
            &TextId::new(format!("{}{EXPLAIN_SUFFIX}", title.as_str())),
        )
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use fs_components_words::{Said, Words};

    use super::*;
    use crate::words::words;

    #[derive(Debug)]
    struct Brings(HashMap<String, String>);
    struct Said1(HashMap<String, String>);
    impl Words for Said1 {
        fn say(&self, id: &TextId, _: &Args) -> Said {
            self.0
                .get(id.as_str())
                .map_or_else(|| Said::missing(id), |t| Said::found(id, t.clone()))
        }
    }
    impl ModuleWords for Brings {
        fn in_locale(&self, _: &Locale) -> Arc<dyn Words> {
            Arc::new(Said1(self.0.clone()))
        }
    }

    fn module(pairs: &[(&str, &str)]) -> ModuleSaid {
        let map = pairs
            .iter()
            .map(|(k, v)| ((*k).to_owned(), (*v).to_owned()))
            .collect();
        ModuleSaid::new(Some(Arc::new(Brings(map))))
    }

    #[test]
    fn the_title_is_the_text_of_the_module_for_the_command() {
        let (texts, en) = (words(&Locale::english()), Locale::english());
        let said = module(&[("person.cmd.me-create", "This is you")]);
        assert_eq!(
            said.title(&texts, &en, &TextId::new("person.cmd.me-create")),
            "This is you"
        );
    }

    #[test]
    fn a_title_nobody_says_is_the_shared_set_up_text_never_the_raw_id() {
        let (texts, en) = (words(&Locale::english()), Locale::english());
        for said in [ModuleSaid::default(), module(&[])] {
            let title = said.title(&texts, &en, &TextId::new("person.cmd.me-create"));
            assert_eq!(title, texts.plain(TITLE_FALLBACK));
            assert_ne!(title, "person.cmd.me-create");
        }
    }

    #[test]
    fn the_explaining_sentence_is_read_by_key_and_absent_means_none() {
        let (texts, en) = (words(&Locale::english()), Locale::english());
        let id = "person.cmd.me-create";
        assert_eq!(
            ModuleSaid::default().explaining(&texts, &en, &TextId::new(id)),
            None
        );
        let said = module(&[(&format!("{id}{EXPLAIN_SUFFIX}"), "Who are you?")]);
        assert_eq!(
            said.explaining(&texts, &en, &TextId::new(id)).as_deref(),
            Some("Who are you?")
        );
    }

    #[test]
    fn a_refusal_nobody_says_is_the_fallback_text_in_both_languages_never_a_text_id() {
        for lang in ["en", "de"] {
            let locale = Locale::from_posix(lang).unwrap();
            let texts = words(&locale);
            let said = ModuleSaid::default().refusal(&texts, &locale, "some-new-code");
            assert!(said.contains("some-new-code"), "{lang}: {said}");
            assert!(said.len() > "some-new-code".len() + 5, "{lang}: {said}");
            assert!(!said.contains("reason"), "{lang}: {said}");
        }
    }

    #[test]
    fn a_refusal_with_a_sentence_of_the_host_or_the_module_is_that_sentence() {
        let (texts, en) = (words(&Locale::english()), Locale::english());
        let host = ModuleSaid::default().refusal(&texts, &en, "locked");
        assert_eq!(host, "You may not do this here");
        let said = module(&[("person-me-exists", "You are set up already")]);
        assert_eq!(
            said.refusal(&texts, &en, "person-me-exists"),
            "You are set up already"
        );
    }

    #[test]
    fn a_row_label_nobody_says_stays_the_id() {
        let (texts, en) = (words(&Locale::english()), Locale::english());
        assert_eq!(
            ModuleSaid::default().say_or_id(&texts, &en, &TextId::new("x.y")),
            "x.y"
        );
    }
}
