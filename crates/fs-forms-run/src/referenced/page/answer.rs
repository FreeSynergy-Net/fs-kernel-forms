//! What the window says about an action and its answer: the words of a `Readable`, the sentence of a refusal.
//!
//! Pattern: Adapter (answers of the port into words of the reader).

use fs_components_mf2::Mf2Texts;
use fs_components_words::{Args, Locale, Readable, TextId, Words as _};
use fs_kernel_decision::{RequestAnswer, Ruling};
use fs_kernel_types::variants::{CommonSets, LanguageChain};
use fs_kernel_types::{CheckedName as _, Language, Surroundings};

use super::Window;
use crate::referenced::Companions;

impl Window {
    pub(super) fn texts(&self) -> Mf2Texts {
        crate::words::words(&self.locale)
    }

    pub(super) fn read(&self, words: &dyn Readable) -> String {
        words.said(&self.around()).text().to_owned()
    }

    /// The head of the confirm step: what comes along, or that nothing else does.
    pub(super) fn head(&self, action: &str, with: &Companions) -> String {
        let id = if with.all().is_empty() {
            "host-referenced-alone"
        } else {
            "host-referenced-with"
        };
        self.about(id, action)
    }

    /// The line under the head of the confirm step that says how many names the yes covers, when more names than `in_sight` are there
    /// (they scroll, so the count is not to be seen at a glance); `None` otherwise.
    pub(super) fn count_line(&self, with: &Companions, in_sight: usize) -> Option<String> {
        let count = with.all().len();
        (count > in_sight).then(|| {
            let args = Args::new().count("count", count as u64);
            self.texts()
                .say(&TextId::new("host-referenced-count"), &args)
                .text()
                .to_owned()
        })
    }

    /// The sentence `id` about the action `action`.
    pub(super) fn about(&self, id: &str, action: &str) -> String {
        let args = Args::new().text("action", action);
        self.texts().say(&TextId::new(id), &args).text().to_owned()
    }

    /// The reader's languages, English last.
    fn around(&self) -> Surroundings {
        let own = self.locale.chain();
        let languages = own
            .iter()
            .chain([&Locale::english()])
            .filter_map(Locale::language)
            .collect::<Vec<Language>>();
        Surroundings::new(LanguageChain::new(languages), CommonSets::default())
    }

    /// The sentence of an answer that is not a yes: the refusal's own, else the host's for the code, else a general one. Never the
    /// code alone.
    pub(super) fn sentence(&self, answer: &RequestAnswer) -> Option<String> {
        let general = || self.texts().plain("host-referenced-refused");
        match answer {
            Ruling::Yes(_) => None,
            Ruling::No(refusal) => {
                let code = refusal.code().as_str();
                let said = refusal.said(&self.around());
                let worded = !said.is_empty() && said != code && !said.starts_with("field=");
                Some(if worded {
                    said.clone()
                } else {
                    crate::refusal_id::ask(&*self.say, code)
                        .or_else(|| crate::overlays_port::reason(&self.texts(), code))
                        .unwrap_or_else(general)
                })
            }
            // neither is a refusal, and neither says the command ran
            Ruling::Nothing => Some(self.texts().plain("host-referenced-nothing")),
            Ruling::NotYet(_) => Some(self.texts().plain("host-referenced-not-yet")),
        }
    }
}
