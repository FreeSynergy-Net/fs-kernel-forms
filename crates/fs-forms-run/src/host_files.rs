//! The last link of the window's sentences: every text of the host's own files (and the placeholder words of a reference), under the
//! id itself and, for a refusal id (`reason.<code>`, `host.refused.<code>` ...), under `host-reason-<code>` or the plain `<code>`. A component that asks for
//! a code the host can say never shows the code.
//!
//! Pattern: Chain of Responsibility (the last handler of [`crate::module_words::SayChain`]; the key itself comes after it).

use fs_components_core::referent;
use fs_components_mf2::Mf2Texts;
use fs_components_words::{Args, Locale, Said, TextId, Words};

use crate::refusal_id::{code_in, is_code};

/// The sentences of the host's files in one language.
pub(crate) struct HostFiles {
    host: Mf2Texts,
    referent: Mf2Texts,
}

impl HostFiles {
    pub(crate) fn new(locale: &Locale) -> Self {
        Self {
            host: crate::words::words(locale),
            referent: Mf2Texts::new(referent::TEXTS, locale),
        }
    }
}

impl Words for HostFiles {
    fn say(&self, id: &TextId, args: &Args) -> Said {
        let found = |said: Said| said.is_found().then(|| said.text().to_owned());
        let own = || {
            let code = code_in(id.as_str()).filter(|c| is_code(c))?;
            let reason = TextId::new(format!("host-reason-{code}"));
            found(self.host.say(&reason, args))
                .or_else(|| found(self.host.say(&TextId::new(code), args)))
        };
        found(self.host.say(id, args))
            .or_else(own)
            .or_else(|| found(self.referent.say(id, args)))
            .map_or_else(|| Said::missing(id), |text| Said::found(id, text))
    }
}
