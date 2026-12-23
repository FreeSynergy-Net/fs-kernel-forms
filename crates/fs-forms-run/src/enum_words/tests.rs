use fs_kernel_types::describe::{FieldDescription, TypeDescription};
use fs_kernel_types::types_capnp::BasicType;

use super::{resolve, unresolved};
use crate::form_data::FormData;
use crate::write::fixture::data;

const WORDS: [&str; 5] = [
    "installed",
    "changed",
    "absent",
    "not-ours",
    "not-confirmed",
];

/// The forms of a module whose type `Package` has the read-only choice field `state`, and a second choice field with the same words.
fn forms() -> Vec<FormData> {
    let state = FieldDescription::new("state", BasicType::Choice)
        .read_only()
        .choices(&WORDS);
    let before = FieldDescription::new("before", BasicType::Choice).choices(&WORDS);
    let description = TypeDescription::new("Package", "fs-module-packages", "none", "package")
        .field(state)
        .field(before);
    vec![data().with_type_description(description)]
}

fn pair(key: &str) -> Vec<(String, String)> {
    vec![(key.to_owned(), "Sentence".to_owned())]
}

#[test]
fn a_state_word_is_handed_to_the_components_as_its_sentence() {
    let heads = [
        ("enum.package-state-installed", "Installed"),
        ("enum.package-state-installed-meaning", "Present and ours."),
        ("enum.package-state-not-ours", "Not ours"),
    ]
    .map(|(k, v)| (k.to_owned(), v.to_owned()));
    let said = resolve(&heads, &forms());
    assert_eq!(
        said,
        [
            ("enum.package.state.installed", "Installed"),
            ("enum.package.state.installed.meaning", "Present and ours."),
            ("enum.package.state.not-ours", "Not ours"),
        ]
        .map(|(k, v)| (k.to_owned(), v.to_owned()))
    );
}

#[test]
fn a_missing_sentence_leaves_the_key_out_so_the_raw_word_is_shown() {
    // no message for `absent`: nothing is handed out under its key, the component falls back to the raw word, never an empty cell
    let said = resolve(&pair("enum.package-state-installed"), &forms());
    assert!(said.iter().all(|(k, _)| k != "enum.package.state.absent"));
    assert!(said.iter().all(|(_, text)| !text.trim().is_empty()));
}

#[test]
fn two_fields_with_the_same_words_each_have_their_own_key() {
    let said = resolve(&pair("enum.package-before-absent"), &forms());
    assert_eq!(said[0].0, "enum.package.before.absent");
}

#[test]
fn a_slip_is_said_and_not_handed_out() {
    let slip = pair("enum.package-state-instaled");
    assert_eq!(unresolved(&slip, &forms()), ["enum.package-state-instaled"]);
    assert_eq!(resolve(&slip, &forms()), []);
    assert_eq!(unresolved(&slip, &[]), Vec::<String>::new());
    assert_eq!(resolve(&slip, &[]), slip);
}
