//! Tests: every key a component's package asks for has a sentence of the host in both languages.
//!
//! Pattern: none (tests).

use super::*;
use crate::components::Components;
use crate::words::words;
use fs_components_core::components::PackageAssets;
use fs_components_words::Locale;

/// The words the packages of the standard registry ask for, minus the refusal words (those are answered from the code).
fn keys(components: &Components) -> Vec<String> {
    components
        .registry()
        .word_keys()
        .into_iter()
        .map(|k| k.as_str().to_owned())
        .collect()
}

#[test]
fn every_key_of_the_packages_has_a_sentence_in_both_languages_never_its_raw_key() {
    let components = Components::standard();
    let keys = keys(&components);
    assert!(!keys.is_empty(), "a package of the standard asks for words");
    for lang in ["en", "de"] {
        let locale = Locale::from_posix(lang).expect("a locale");
        let said = component_words(&words(&locale), &components, &[]);
        let channels = channel_keys();
        assert_eq!(channels.len(), 3, "{lang}: the head keys are data");
        for key in keys.iter().chain(&channels) {
            let text = said
                .get(key)
                .unwrap_or_else(|| panic!("{lang}: no sentence for `{key}`"));
            assert!(
                !text.is_empty()
                    && text != key
                    && text != &crate::word_key::word_key(key)
                    && !text.contains("channel"),
                "{lang}: `{key}` shows raw as `{text}`"
            );
        }
    }
}

#[test]
fn a_refusal_word_is_the_host_sentence_of_its_code_first() {
    let locale = Locale::english();
    let components = Components::standard();
    let said = component_words(&words(&locale), &components, &[]);
    // `conflict` has a sentence of the host: it wins over the component's own words
    assert_eq!(
        said.get("kanban.refused.conflict").map(String::as_str),
        Some("Someone changed this meanwhile; look again")
    );
    // `no-board` has none: the component's own sentence stays
    assert_eq!(
        said.get("kanban.refused.no-board").map(String::as_str),
        Some("There is no board")
    );
}

#[test]
fn without_components_no_word_of_theirs_is_asked() {
    let locale = Locale::english();
    let said = component_words(&words(&locale), &Components::none(), &[]);
    assert!(!said.contains_key("kanban.new_column"));
}
