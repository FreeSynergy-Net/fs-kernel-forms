//! A real double click on a row of a `grid` list: the drawn rows are still there afterwards (fs-kernel-components 0.11.0 keeps
//! the live list over a refresh; before, the second click emptied it). `FS_PICTURE_OUT=<dir>` keeps the pictures.
//!
//! Pattern: none (tests).

#[allow(dead_code)]
// the rig of the drawn runs: this binary uses only the open window and its pictures
mod drawn_common;
mod sample_source;
mod unmarked;

use std::path::Path;

use drawn_common::{Drawn, differing};
use fs_forms_testdata::SourceSpec;

/// The released people list: a `grid` beside the chosen person.
const NAME: &str = "people/P-F1-liste";
/// The words of the first row, a row nobody clicks: `(left, top, width, height)`.
const FIRST_ROW: (u32, u32, u32, u32) = (30, 98, 200, 28);

/// The ids of the first cells of the rows, from the same made data the window reads.
fn cells() -> Vec<String> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("../../forms/{NAME}.toml"));
    let text = std::fs::read_to_string(path).expect("the description");
    let source = SourceSpec::from_wish_text(&text).expect("the wish reads");
    let records = sample_source::records_may(source, &[]);
    let forms = records.forms();
    let rows = forms.iter().flat_map(|f| &f.rows);
    rows.map(|r| format!("#rows-cell-{}-label", r.key))
        .collect()
}

#[test]
#[cfg_attr(
    windows,
    ignore = "wgpu Validation Error on windows-2022 without a GPU adapter"
)]
fn a_double_click_on_a_grid_row_does_not_empty_the_list() {
    let Some(mut w) = Drawn::open(NAME, &[]) else {
        return;
    };
    let cells = cells();
    let drawn: Vec<&String> = cells.iter().filter(|c| w.ui.find(c).is_some()).collect();
    assert!(drawn.len() > 1, "rows are drawn: {cells:?}");
    let before = w.shot("grid-1-open");

    // two clicks without a frame's time between them: the router counts them as a double click
    w.ui.click(drawn[1]).click(drawn[1]).settle();
    w.ui.advance(600);
    w.ui.settle();
    let after = w.shot("grid-2-double-clicked");

    for cell in &drawn {
        assert!(w.ui.find(cell).is_some(), "{cell} is still drawn");
    }
    // the drawn words of a row nobody clicked are still on screen (the element alone says nothing about the picture)
    assert!(
        differing(&before, &after, FIRST_ROW) < 100,
        "the first row is still shown"
    );
}
