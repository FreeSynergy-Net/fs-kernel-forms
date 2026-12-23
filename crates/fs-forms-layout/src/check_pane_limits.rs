//! The pane limits of the children of a `split` frame: a length must be spelled in a known unit, the minimum must not exceed the
//! maximum, a height limit has no meaning on a row (its panes stand beside each other, their height is the frame's), and `overflow =
//! visible` is refused because every pane of a split has a neighbour (its content would paint over the divider and catch clicks).
//! Every refusal names the pane (`elem`, `place`), never the text of the value.
//!
//! Pattern: Template method (one walk over the place tree, appending codes; see `check_places`).

use crate::codes::LayoutCode;
use crate::doc::{Item, PageDoc};
use crate::ids::ElemId;
use crate::pane_limits::{Length, Overflow};
use crate::place::{AttrDoc, PlaceNode};
use fs_kernel_types::coded::Coded;

/// The frame whose children are panes beside a neighbour.
const SPLIT: &str = "split";

fn text<'a>(set: &'a [Item<AttrDoc>], name: &str) -> Option<&'a str> {
    set.iter()
        .find(|a| a.v.name == name)
        .and_then(|a| a.v.value.as_text())
}

fn refuse(pane: &Item<PlaceNode>, name: &str, cause: &str, out: &mut Vec<Coded<LayoutCode>>) {
    out.push(
        Coded::new(LayoutCode::PaneLimitInvalid)
            .with_text(
                "elem",
                pane.elem.as_ref().map_or("", ElemId::as_str).to_string(),
            )
            .with_text("place", pane.v.place().to_string())
            .with_text("name", name.to_string())
            .with_text("cause", cause.to_string()),
    );
}

fn pane(
    set: &[Item<AttrDoc>],
    row: bool,
    item: &Item<PlaceNode>,
    out: &mut Vec<Coded<LayoutCode>>,
) {
    let mut length = |name: &str| -> Option<Length> {
        let word = text(set, name)?;
        let parsed = Length::parse(word);
        if parsed.is_none() {
            refuse(item, name, "unit-unknown", out);
        }
        parsed
    };
    let (min_w, max_w) = (length("min-width"), length("max-width"));
    let (min_h, max_h) = (length("min-height"), length("max-height"));
    for (low, high, name) in [(min_w, max_w, "min-width"), (min_h, max_h, "min-height")] {
        // Only lengths in the same unit can be compared without the size of the frame.
        if let (Some(low), Some(high)) = (low, high)
            && same_unit_above(low, high)
        {
            refuse(item, name, "min-above-max", out);
        }
    }
    if row {
        for name in ["min-height", "max-height"] {
            if set.iter().any(|a| a.v.name == name) {
                refuse(item, name, "height-on-row", out);
            }
        }
    }
    if let Some(word) = text(set, "overflow") {
        match Overflow::parse(word) {
            None => refuse(item, "overflow", "overflow-unknown", out),
            Some(Overflow::Visible) => refuse(item, "overflow", "visible-beside-neighbour", out),
            Some(_) => {}
        }
    }
}

fn same_unit_above(low: Length, high: Length) -> bool {
    match (low, high) {
        (Length::Px(a), Length::Px(b))
        | (Length::Em(a), Length::Em(b))
        | (Length::Percent(a), Length::Percent(b)) => a > b,
        _ => false,
    }
}

fn go(items: &[Item<PlaceNode>], out: &mut Vec<Coded<LayoutCode>>) {
    for i in items {
        let PlaceNode::Frame(f) = &i.v else { continue };
        if f.frame == SPLIT {
            let row = text(&f.set, "axis").is_none_or(|a| a != "column");
            for child in &f.children {
                match &child.v {
                    PlaceNode::Block(b) => pane(&b.set, row, child, out),
                    PlaceNode::Frame(c) => pane(&c.set, row, child, out),
                    PlaceNode::Frontend(_) => {}
                }
            }
        }
        go(&f.children, out);
    }
}

/// The problems of the pane limits of the tree of one page.
pub(crate) fn check(page: &PageDoc, out: &mut Vec<Coded<LayoutCode>>) {
    go(&page.places, out);
}
