//! The geometry of the strip beside the main area: the shares of the divider and the widths of the two regions.
//!
//! Pattern: Pure Function (numbers in, numbers out; testable without a window).

/// The start width of the strip (the side list), in pixels; a narrower window gives the main area at least [`MIN_MAIN`].
pub(super) const SIDE_W: f32 = 220.0;
/// The strip is never narrower than this when the person moves the divider (the window may still squeeze it below, see [`widths`]).
pub(super) const LEAST_W: f32 = 120.0;
/// The thickness of the splitter's divider (`view::BAR` there, 8 px; the module does not export it).
pub(super) const BAR: f32 = 8.0;
/// One press of an arrow key on the divider, in percent.
pub(super) const STEP: f64 = 5.0;
/// The main area is never narrower than this; below it the strip gives way.
pub(super) const MIN_MAIN: f32 = 320.0;
/// The padding of a region.
pub(super) const PAD: f32 = 24.0;

/// The length the strip and the main area share: the window without the divider.
pub(crate) fn run_of(width: f32) -> f32 {
    (width - BAR).max(1.0)
}

/// The least and the most the strip may take of [`run_of`], in percent: never less than [`LEAST_W`], never so much that the main
/// area is narrower than [`MIN_MAIN`] (a window too narrow for both gives `(0, 0)`: no strip).
pub(crate) fn limits(run: f32) -> (f64, f64) {
    let most = f64::from((run - MIN_MAIN).max(0.0) / run * 100.0);
    let least = f64::from(LEAST_W / run * 100.0).min(most);
    (least, most)
}

/// Where the strip starts: [`SIDE_W`] of `run`, in percent, within [`limits`].
pub(crate) fn start_share(run: f32) -> f64 {
    let (least, most) = limits(run);
    f64::from(SIDE_W / run * 100.0).clamp(least, most)
}

/// The widths of the strip and of the main area for a window of `width` when the strip takes `share` percent of what the divider
/// leaves; no strip when there is none to show or the window has no room for both. The two and the divider add up to `width`.
pub(crate) fn widths(width: f32, has_side: bool, share: f64) -> (f32, f32) {
    let run = run_of(width);
    if !has_side || run <= MIN_MAIN {
        return (0.0, width);
    }
    let (least, most) = limits(run);
    // the same sum as the splitter's own
    #[allow(clippy::cast_possible_truncation)]
    let side = run * (share.clamp(least, most) / 100.0) as f32;
    (side, run - side)
}
