//! The page itself: the strip and the main area, with the movable divider between them.
//!
//! Pattern: Adapter (the regions of a page in, one element with a splitter out).

use fs_components::blinc::layout::div::{Div, div};
use fs_components_widgets::splitter::Splitter;

use super::{DIVIDER, Page, STEP, limits, run_of, split, start_share, widths};

impl Page {
    /// The page itself: the strip and the main area, a movable divider between them when there is a strip and room for it.
    pub(super) fn body(&self, width: f32, height: f32) -> Div {
        let regions = split(&self.frame, &self.parts);
        let run = run_of(width);
        if regions.side.is_empty() || widths(width, true, start_share(run)).0 <= 0.0 {
            return div().flex_row().w(width).h(height).child(self.region(
                &regions.main,
                width,
                height,
            ));
        }
        let name = crate::words::words(&self.ctx.locale).plain(DIVIDER);
        // the share is kept with the window (any share; the divider drawn takes the limits of this width) and reported on every move
        let kept = self.ctx.mounts.strip(&name, start_share(run));
        let (least, most) = limits(run);
        let divider = Splitter::new(&name, kept.position(), least, most, STEP)
            .id("fs-forms-side-split")
            .on_move({
                let kept = kept.clone();
                move |percent| kept.set(percent)
            });
        let (strip, main) = (self.clone(), self.clone());
        let (side_parts, main_parts) = (regions.side, regions.main);
        let (at_strip, at_main) = (divider.clone(), divider.clone());
        let built = divider.build(
            width,
            height,
            move || {
                let (side_w, _) = widths(width, true, at_strip.position());
                strip
                    .region(&side_parts, side_w, height)
                    .class("fs-forms-side")
            },
            move || {
                let (_, main_w) = widths(width, true, at_main.position());
                main.region(&main_parts, main_w, height)
            },
        );
        div().w(width).h(height).child(built)
    }
}
