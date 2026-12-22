//! The chain of the sentences: the host first, the module second, the key last.
//!
//! Pattern: Characterization test of a Chain of Responsibility (`SayChain`).

use fs_components_mf2::{Mf2Texts, Source};
use fs_components_words::Locale;

use super::SayWith;
use super::*;

const MODULE: &[Source] = &[Source {
    language: "en",
    text: "person.emails = Email addresses\nchannel.label = Module says name\n",
}];

fn chain() -> SayChain {
    let module: Arc<dyn Words> = Arc::new(Mf2Texts::new(MODULE, &Locale::english()));
    let host = HashMap::from([("channel.label".to_owned(), "Name".to_owned())]);
    SayChain::new(host, Some(module))
}

#[test]
fn the_host_answers_first() {
    assert_eq!(chain().say("channel.label"), "Name");
}

#[test]
fn the_module_answers_what_the_host_has_not() {
    assert_eq!(chain().say("person.emails"), "Email addresses");
}

#[test]
fn nobody_having_a_sentence_the_key_stays() {
    assert_eq!(chain().say("person.nothing"), "person.nothing");
    let alone = SayChain::new(HashMap::new(), None);
    assert_eq!(alone.say("person.emails"), "person.emails");
}

#[test]
fn a_reference_with_no_name_is_a_sentence_in_both_languages_never_its_code() {
    use crate::names::Referred;
    use fs_kernel_interfaces::module::Named;

    for lang in ["en", "de"] {
        let locale = Locale::from_posix(lang).expect("a locale");
        let chain = SayChain::new(HashMap::new(), None).backed_by(&locale);
        for referred in [
            Referred::NoOwner,
            Referred::OwnerTwice,
            Referred::Unreachable,
            Referred::Answer(Named::Gone),
            Referred::Answer(Named::NotShown),
            Referred::Pending,
        ] {
            let said = referred.look().shown(&|key| chain.say(key)).into_string();
            assert!(
                !said.starts_with("ref-") && !said.starts_with("host-"),
                "{lang}: {said}"
            );
        }
        for code in ["ref-kind-unknown", "ref-search-absent", "ref-no-owner"] {
            for key in [code.to_owned(), format!("reason.{code}")] {
                let said = chain.say(&key);
                assert!(said != key && said != code, "{lang}: {key}");
            }
        }
    }
}
