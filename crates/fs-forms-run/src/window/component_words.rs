//! The words the components and the member list ask for by key.
//!
//! The keys come from the packages of the registry the host handed in (`ComponentPackage::words`), so no component is named here;
//! the sentences are the host's own (its MF2 files, the ids are the keys with a hyphen where the key has a dot). A refusal word
//! (`<component>.refused.<code>`) is answered with the host's sentence of the code first (`host.refused.<code>`); the component's own
//! sentence is only used for a code the host has none for.
//!
//! Pattern: Adapter (the keys of the registry's packages in, MF2 files of the host in, a map key to sentence out).

use std::collections::HashMap;

use fs_components_core::components::{PackageAssets, WordKey};
use fs_components_mf2::Mf2Texts;
use fs_components_words::{Args, TextId, Words};

use crate::components::Components;
use crate::word_key::word_key;

/// The head keys of a column of the member list, by channel: the ids `channel-<name>` of the host's word files (the ids are the data),
/// asked as `channel.<name>`.
pub(super) fn channel_keys() -> Vec<String> {
    crate::words::ids_with_prefix("channel-")
        .into_iter()
        .filter_map(|id| id.strip_prefix("channel-"))
        .map(|name| format!("channel.{name}"))
        .collect()
}

/// The sentence the host has for the word key `key`, if any.
fn own(texts: &Mf2Texts, key: &str) -> Option<String> {
    let said = texts.say(&TextId::new(word_key(key)), &Args::new());
    said.is_found().then(|| said.text().to_owned())
}

/// The sentence of a refusal word: the host's sentence of its code first, else the word's own sentence.
fn refusal(texts: &Mf2Texts, key: &str, code: &str) -> Option<String> {
    crate::overlays_port::reason(texts, code).or_else(|| own(texts, key))
}

/// The sentence of each key the components ask for: the keys of the packages of `components`, the heads of the member list from the
/// host's files, the refusals of the host, and the words of the description last (they win over the host defaults, `collect` keeps
/// the later one). A key the host has no sentence for is left out, so the words of the module can answer it (`SayChain`).
pub(super) fn component_words(
    texts: &Mf2Texts,
    components: &Components,
    heads: &[(String, String)],
) -> HashMap<String, String> {
    let keys = components.registry().word_keys();
    keys.into_iter()
        .map(|key: &WordKey| key.as_str())
        .filter_map(|key| {
            let said = match crate::refusal_id::code_in(key) {
                Some(code) => refusal(texts, key, code),
                None => own(texts, key),
            };
            said.map(|text| (key.to_owned(), text))
        })
        .chain(
            channel_keys()
                .iter()
                .filter_map(|k| own(texts, k).map(|text| (k.clone(), text))),
        )
        .chain(crate::overlays_port::reasons(texts))
        .chain(heads.iter().cloned())
        .collect()
}
