//! The context of a window in another language: its sentences, date names and language are the other's; a language without a file
//! falls back to English (never a blank, never the bare key). No session is read here (`in_language` takes the language).
//!
//! Pattern: Characterization test of `Ctx::in_language`.

use std::sync::Arc;

use fs_components_core::components::PackageAssets;
use fs_components_mf2::NoDates;
use fs_components_words::Locale;

use super::ctx_of;
use crate::after_write::AfterWrite;
use crate::components::Components;
use crate::records::NoRecords;
use crate::style::StyleCell;
use crate::view::View;
use crate::words::words;
use fs_kernel_types::SystemClock;

#[test]
fn the_context_of_a_window_says_its_words_in_the_other_language_and_falls_back_to_english() {
    let english = Locale::english();
    let keys: Vec<String> = Components::standard()
        .registry()
        .word_keys()
        .into_iter()
        .map(|k| k.as_str().to_owned())
        .filter(|k| crate::refusal_id::code_in(k).is_none())
        .collect();
    let ctx = ctx_of(
        &words(&english),
        &english,
        &View::default().with_components(Components::standard()),
        Arc::new(NoRecords),
        Arc::new(StyleCell::default()),
        (
            AfterWrite::default(),
            Arc::new(SystemClock),
            Arc::new(NoDates),
        ),
    );
    // the words of the components: the keys the host has a sentence for in both languages
    let said =
        |c: &crate::draw::Ctx| -> Vec<String> { keys.iter().map(|k| c.say.say(k)).collect() };
    let german = ctx.in_language(&Locale::parse("de").expect("de"));
    assert_eq!(german.locale.primary(), "de");
    // the parts are made once per language and shared by the pages of the window
    let page_two = ctx.in_language(&Locale::parse("de").expect("de"));
    assert!(Arc::ptr_eq(&german.overlays, &page_two.overlays));
    assert_ne!(said(&german), said(&ctx), "another language, other words");
    // no file for French: the chain ends in English, not in a blank or the key
    let french = ctx.in_language(&Locale::parse("fr").expect("fr"));
    assert_eq!(french.locale.primary(), "fr");
    assert_eq!(said(&french), said(&ctx));
    assert!(
        said(&french)
            .iter()
            .zip(&keys)
            .all(|(w, k)| !w.is_empty() && w != k)
    );
}
