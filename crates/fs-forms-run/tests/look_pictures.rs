//! The look words of the starter reach the window host and change what it draws: `--style NAME` and `--color-scheme light|dark`, for
//! every style of `StyleId::ALL`. The environment says the OPPOSITE scheme, so the word is what decides, not the desktop.
//!
//! Tests: pixel tests (skipped without a graphics adapter, no window is opened, no session). Mutants: `--color-scheme` is ignored ->
//! light and dark are the same picture; a style is ignored -> two styles draw the same.

mod sample_source;
mod support;
use std::collections::BTreeSet;
use support::{board, draw_sample, out_dir};

use fs_components_styles::StyleId;

#[test]
#[cfg_attr(
    windows,
    ignore = "wgpu Validation Error on windows-2022 without a GPU adapter"
)]
fn every_style_draws_differently_and_the_color_scheme_word_decides_light_or_dark() {
    let (_keep, dir) = out_dir();
    let board = board();
    let mut light = BTreeSet::new();
    let mut dark = BTreeSet::new();
    for id in StyleId::ALL {
        let name = id.name();
        let mut pair = Vec::new();
        for (word, against, seen) in [("light", "dark", &mut light), ("dark", "light", &mut dark)] {
            let path = dir.join(format!("look-{name}-{word}.png"));
            let Some(p) = draw_sample(
                &[
                    "--description",
                    &board,
                    "--sample-data",
                    "--style",
                    name,
                    "--color-scheme",
                    word,
                ],
                against,
                &path,
            ) else {
                return; // no graphics adapter: said by the support, nothing proven here
            };
            assert!(
                seen.insert(p.rgb.clone()),
                "{name}/{word}: draws like another style"
            );
            pair.push(p.rgb);
        }
        // Craft is the same in both schemes by design (the look_live proof says so), so it is left out of this one assertion only.
        if id != StyleId::Craft {
            assert_ne!(pair[0], pair[1], "{name}: light and dark differ");
        }
    }
}
