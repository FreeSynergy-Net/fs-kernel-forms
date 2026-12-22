//! The answers of the records to a request: [`RequestAnswer`] (`fs-kernel-decision`), no answer type of a component. Done is
//! [`accepted`]; a refusal is a code with no sentence of its own ([`refused`]), or one that names the field the module refuses
//! ([`refused_field`]). Split off `records.rs` (which re-exports them: the paths do not change).
//!
//! Pattern: Result Object (the standard's `Ruling<Accepted, Refusal>`) with small constructors; the field rides in the text of the refusal
//! (a `Refusal` has no parameters: card "fs-kernel-decision: a field slot for a refusal", then this file reads it from there).

use fs_kernel_decision::{Accepted, NO_SAY, ReasonCode, Refusal, RequestAnswer, Ruling};
use fs_kernel_types::contract_name::CheckedName;
use fs_kernel_types::variants::{CommonSets, LanguageChain};
use fs_kernel_types::{BasicValue, ObjectName, Surroundings, Text, TextObject, Translated};

/// The answer "done".
pub fn accepted() -> RequestAnswer {
    Ruling::Yes(Accepted::new())
}

/// The code as the standard names it (a dotted lower-case word): letters are lower-cased and every other character becomes `-`
/// (a module's own code is data and may be written otherwise); a code with nothing usable is `no-say`.
fn code_of(code: &str) -> ReasonCode {
    let mut word = String::new();
    for c in code.chars().map(|c| c.to_ascii_lowercase()) {
        let c = if c.is_ascii_lowercase() || c.is_ascii_digit() || c == '.' {
            c
        } else {
            '-'
        };
        // the form of the standard: a part starts with a letter, a hyphen is single and never at an end of a part
        let part_start = word.is_empty() || word.ends_with('.');
        let after_mark = word.ends_with(['.', '-']);
        let ok = if part_start {
            c.is_ascii_lowercase()
        } else if after_mark {
            c.is_ascii_lowercase() || c.is_ascii_digit()
        } else {
            true
        };
        if !ok || word.len() >= fs_kernel_decision::DOTTED_NAME_MAX {
            continue;
        }
        word.push(c);
    }
    ReasonCode::parse(word.trim_end_matches(['-', '.'])).unwrap_or(NO_SAY)
}

/// The text object of a refusal: `said` as the one untagged sentence; empty = none (the refusal then shows its code).
fn text_of(said: &str) -> TextObject<Text> {
    let values = Text::parse(said).map_or_else(|_| Translated::default(), Translated::plain);
    TextObject::new(
        ObjectName::parse("host.refusal").expect("a fixed name"),
        values,
    )
}

/// A refusal by code: the host says no code-only reason (the sentence comes from the words of the reader, `Refusal::said` falls back
/// to the code).
pub fn refused(code: &str) -> RequestAnswer {
    Ruling::No(Refusal::new(code_of(code), text_of("")))
}

/// The text a refusal carries when it names a field: `field=<name>`; [`field_of`] reads it back.
const FIELD: &str = "field=";

/// A refusal by code that names the field of the command it is about (the module said which argument it refuses).
pub fn refused_field(code: &str, field: &str) -> RequestAnswer {
    Ruling::No(Refusal::new(
        code_of(code),
        text_of(&format!("{FIELD}{field}")),
    ))
}

/// The field a refusal names, if it does (see [`refused_field`]).
#[must_use]
pub fn field_of(refusal: &Refusal) -> Option<String> {
    let around = Surroundings::new(LanguageChain::new(Vec::new()), CommonSets::default());
    refusal.said(&around).strip_prefix(FIELD).map(str::to_owned)
}

/// The code of the answer when it is a refusal (a ruling that is not decided shows its own: see [`code_of_answer`]).
#[must_use]
pub fn code_of_answer(answer: &RequestAnswer) -> Option<String> {
    match answer {
        Ruling::No(refusal) => Some(refusal.code().as_str().to_owned()),
        Ruling::Nothing => Some(NO_SAY.as_str().to_owned()),
        Ruling::NotYet(_) | Ruling::Yes(_) => None,
    }
}

/// The answer of records that cannot do an operation.
pub(crate) fn unsupported() -> RequestAnswer {
    refused("unsupported")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_refusal_keeps_its_code_and_names_its_field_only_when_told() {
        let Ruling::No(plain) = refused("form-source-conflict") else {
            panic!("a refusal")
        };
        assert_eq!(plain.code().as_str(), "form-source-conflict");
        assert_eq!(field_of(&plain), None);
        let Ruling::No(named) = refused_field("form-write-missing", "title") else {
            panic!("a refusal")
        };
        assert_eq!(named.code().as_str(), "form-write-missing");
        assert_eq!(field_of(&named).as_deref(), Some("title"));
    }

    #[test]
    fn a_code_of_a_module_is_written_in_the_form_of_the_standard_and_never_lost() {
        let code = |c: &str| code_of_answer(&refused(c)).expect("a refusal");
        assert_eq!(code("Not_Allowed"), "not-allowed");
        assert_eq!(code("a--b"), "a-b");
        assert_eq!(code("1x"), "x");
        assert_eq!(code(""), "no-say");
        assert_eq!(code_of_answer(&accepted()), None);
        assert_eq!(code_of_answer(&Ruling::Nothing).as_deref(), Some("no-say"));
        assert_eq!(
            code_of_answer(&fs_kernel_decision::ask(None)),
            None,
            "a question is no code"
        );
    }
}
