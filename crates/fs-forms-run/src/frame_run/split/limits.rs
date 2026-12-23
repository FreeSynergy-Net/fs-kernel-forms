//! The limits of the panes of a `split`: what `min-width`, `max-width` (a row) or `min-height`, `max-height` (a column) of a pane
//! mean for the divider next to it, and the `overflow` word of a pane. The spelling is read by `fs-forms-layout` (one parse); here the
//! lengths turn into pixels for the run the divider divides.
//!
//! Pattern: Value Object (the limits of one pane) with a pure function for the range of a divider.

use fs_forms_layout::{Length, Overflow};

use super::Axis;
use crate::parts::Part;
use crate::place_info::PlaceInfo;

/// The size of one em in pixels (the contract spells sizes in em; the theme's font size is not known to the host yet).
const EM_PIXELS: f64 = 16.0;
/// No pane is narrower than this share (percent) of what its divider divides, unless it says a limit itself.
pub(super) const FLOOR_SHARE: f64 = 10.0;
/// The divider's own safety floor in pixels: its handle plus one scrollbar. A pane never goes below it, whatever it says.
const SAFETY_FLOOR: f64 = 24.0;

/// The limits of one pane along the axis of its split.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct PaneLimit {
    pub(super) min: Option<Length>,
    pub(super) max: Option<Length>,
    pub(super) overflow: Option<Overflow>,
}

impl PaneLimit {
    /// The limits a pane declares in its placement; a word that does not read is ignored (the load check refuses it).
    pub(super) fn of(part: &Part, axis: Axis) -> Self {
        let (Part::Block { info, .. } | Part::Frame { info, .. }) = part else {
            return Self::default();
        };
        Self::from_info(info, axis)
    }

    fn from_info(info: &PlaceInfo, axis: Axis) -> Self {
        let (min, max) = match axis {
            Axis::Row => ("min-width", "max-width"),
            Axis::Column => ("min-height", "max-height"),
        };
        let length = |name| info.option(name).and_then(Length::parse);
        Self {
            min: length(min),
            max: length(max),
            overflow: info.option("overflow").and_then(Overflow::parse),
        }
    }

    fn min_pixels(&self, whole: f64) -> Option<f64> {
        self.min.map(|l| l.pixels(EM_PIXELS, whole))
    }

    fn max_pixels(&self, whole: f64) -> Option<f64> {
        self.max.map(|l| l.pixels(EM_PIXELS, whole))
    }
}

/// The least and the greatest position (percent of `run`) of the divider that stands before pane `n` and divides the panes from `n`
/// on. `whole` is the length of the whole frame along the axis (what a `%` limit is a share of), `bar` the thickness of a divider.
///
/// Pane `n` is the first pane of the divider, the panes after it the rest. When the minima of both sides add up to more than the run,
/// the divider clamps to the first pane's minimum (the frame scrolls).
pub(super) fn range(panes: &[PaneLimit], n: usize, run: f64, whole: f64, bar: f64) -> (f64, f64) {
    if run <= 0.0 {
        return (0.0, 100.0);
    }
    let own = panes.get(n).copied().unwrap_or_default();
    let rest = panes.get(n + 1..).unwrap_or_default();
    let floor = (run * FLOOR_SHARE / 100.0).max(SAFETY_FLOOR);
    let first_min = own.min_pixels(whole).map_or(floor, |m| m.max(SAFETY_FLOOR));
    let first_max = own.max_pixels(whole).unwrap_or(run);
    let declared: f64 = rest.iter().filter_map(|p| p.min_pixels(whole)).sum();
    let dividers_after = f64::from(u32::try_from(rest.len().saturating_sub(1)).unwrap_or(u32::MAX));
    let rest_min = if rest.iter().any(|p| p.min.is_some()) {
        (declared + dividers_after * bar).max(SAFETY_FLOOR)
    } else {
        floor
    };
    // only the last pane of the chain is the whole rest: a maximum of an inner pane does not bound it
    let rest_max = match rest {
        [only] => only.max_pixels(whole),
        _ => None,
    };
    let low = first_min.max(rest_max.map_or(0.0, |m| run - m));
    let high = first_max.min(run - rest_min);
    let (low, high) = if low > high {
        let at = first_min.min(run);
        (at, at)
    } else {
        (low, high)
    };
    let share = |pixels: f64| (pixels / run * 100.0).clamp(0.0, 100.0);
    (share(low), share(high))
}
