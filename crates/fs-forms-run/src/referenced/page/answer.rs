//! What the window says and does with an answer of the port: the words of a `Readable`, the sentence of a refusal, one press.
//!
//! Pattern: Command execution behind a guard (the press), split from the drawing (`page`).

use std::sync::Mutex;

use fs_components_mf2::Mf2Texts;
use fs_components_words::{Args, Locale, Readable, TextId, Words as _};
use fs_kernel_decision::{RequestAnswer, Ruling};
use fs_types::variants::{CommonSets, LanguageChain};
use fs_types::{CheckedName as _, Language, Surroundings};

use super::{State, Window, lock};
use crate::referenced::{Companions, InvokeAction};
use crate::repaint::{BlincRepaint, Repaint as _};
use crate::replaying::Replay;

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
        let head = self
            .texts()
            .say(&TextId::new(id), &Args::new().text("action", action));
        head.text().to_owned()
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

/// One press of the button drawn in `round`.
pub(super) fn press(
    of: &Window,
    state: &Mutex<State>,
    round: u64,
    (invoke, shown): (&dyn InvokeAction, &Companions),
) {
    if lock(state).round != round {
        return;
    }
    // a replayed click is not a person
    if Replay::active() {
        lock(state).refused = Some(of.texts().plain("host-reason-human-only"));
        return;
    }
    {
        let mut state = lock(state);
        state.round += 1;
        state.pending = None;
    }
    // no lock is held while the module answers: it may take long and may draw again
    let answer = invoke.invoke(shown);
    let refused = of.sentence(&answer);
    let done = refused.is_none();
    {
        let mut state = lock(state);
        state.refused = refused;
        state.asked = None;
    }
    if done {
        of.after.fire();
    }
    BlincRepaint.wake();
}
