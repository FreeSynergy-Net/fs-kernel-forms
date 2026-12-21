//! The text id of a refusal the HOST owns: `host.refused.<code>`. The host asks it for the sentence of a refusal code, in ONE place (this
//! file); nobody builds the string by hand. The ids of before keep an answer (`<component>.refused.<code>`, `menu.refused.<code>`,
//! `reason.<code>` and the bare `<code>`): the host reads a code out of any of them ([`code_in`]) and, asking, falls back from its own id
//! to `reason.<code>` ([`ask`]), so no component and no description that still uses them breaks (additive).
//!
//! Pattern: Naming (one function names the id, one reads a code back) over the `say` of the window; the fallback is a Chain of Responsibility of two.

use fs_components_words::Args;

use crate::module_words::SayWith;

/// The id the host owns.
const HOST: &str = "host.refused.";
/// The ids of before the host owned one; still answered.
const OLD: [&str; 3] = ["menu.refused.", "reason.", ".refused."];

/// THE text id of the refusal code `code`.
#[must_use]
pub(crate) fn text_id(code: &str) -> String {
    format!("{HOST}{code}")
}

/// The id the host asked before `host.refused.` (kept as the fallback of [`ask`]).
fn old_id(code: &str) -> String {
    format!("reason.{code}")
}

/// The code a refusal text id names (the host's own or one of the old forms; `<component>.refused.<code>` too); `None` = not a refusal id.
#[must_use]
pub(crate) fn code_in(key: &str) -> Option<&str> {
    key.strip_prefix(HOST)
        .or_else(|| {
            OLD.iter().find_map(|p| {
                p.strip_prefix('.')
                    .map_or(key.strip_prefix(p), |_| key.split_once(p).map(|(_, c)| c))
            })
        })
        .filter(|code| !code.is_empty())
}

/// What a person is told for `code`: the host's sentence, else the module's word for the code, else the general sentence that names
/// it; the code alone only when `say` has no words at all.
#[must_use]
pub(crate) fn sentence(say: &dyn SayWith, code: &str) -> String {
    ask(say, code)
        .or_else(|| Some(say.say(code)).filter(|said| said != code))
        .or_else(|| {
            let args = Args::new().text("code", code);
            Some(say.say_with(UNKNOWN, &args)).filter(|said| said != UNKNOWN)
        })
        .unwrap_or_else(|| code.to_owned())
}

/// The shared text for a refusal code nobody has a sentence for.
pub(crate) const UNKNOWN: &str = "host-reason-unknown";

/// The codes whose `host-reason-<code>` text is a general fallback (it names the code or says "not finished"), not the sentence of one
/// refusal the host raises: they are never listed as "a code the host has a sentence for". Defined once, here.
pub(crate) const FALLBACK_CODES: &[&str] =
    &["unknown", "unsupported", "no-say", "form-source-rejected"];

/// Whether `text` is written like a code (not a sentence): lower-case letters, digits, `-`, `_` and `.`.
#[must_use]
pub(crate) fn is_code(text: &str) -> bool {
    !text.is_empty()
        && text
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b"-_.".contains(&b))
}

/// The sentence of the refusal `code`: the host's id first, then the id of before; `None` = the host has no sentence (`say` answers an
/// id nobody says as itself).
#[must_use]
pub(crate) fn ask(say: &dyn SayWith, code: &str) -> Option<String> {
    [text_id(code), old_id(code)]
        .into_iter()
        .find_map(|id| Some(say.say(&id)).filter(|said| said != &id))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_host_names_one_id_and_reads_a_code_out_of_every_old_form() {
        assert_eq!(text_id("conflict"), "host.refused.conflict");
        for key in [
            "host.refused.conflict",
            "menu.refused.conflict",
            "reason.conflict",
            "kanban.refused.conflict",
        ] {
            assert_eq!(code_in(key), Some("conflict"), "{key}");
        }
        assert_eq!(code_in("toast.undo"), None);
        assert_eq!(code_in("host.refused."), None);
    }

    #[test]
    fn asking_prefers_the_host_id_and_falls_back_to_the_old_one() {
        let both = |k: &str| match k {
            "host.refused.a" => "new".to_owned(),
            "reason.a" => "old".to_owned(),
            other => other.to_owned(),
        };
        assert_eq!(ask(&both, "a").as_deref(), Some("new"));
        let old_only = |k: &str| match k {
            "reason.a" => "old".to_owned(),
            other => other.to_owned(),
        };
        assert_eq!(ask(&old_only, "a").as_deref(), Some("old"));
        assert_eq!(ask(&old_only, "zzz"), None);
    }
}
