//! The page itself: the strip and the main area, with the movable divider between them.
//!
//! Pattern: Adapter (the regions of a page in, one element with a splitter out). Each step is its own small function: in a debug
//! build a function keeps the room of ALL its temporaries at once, and this one runs on the deep path of a window's first drawing
//! (a Windows main thread has 1 MB), so the one-piece version overflowed the stack there.

use std::cell::Cell;
use std::sync::Arc;

use fs_components::blinc::layout::div::{Div, div};
use fs_components_widgets::splitter::Splitter;

use super::{DIVIDER, Page, Regions, STEP, limits, run_of, split, start_share, widths};
use crate::parts::Part;

impl Page {
    /// The page itself: the strip and the main area, a movable divider between them when there is a strip and room for it.
    pub(super) fn body(&self, width: f32, height: f32) -> Div {
        let regions = split(&self.frame, &self.parts);
        if regions.side.is_empty() || widths(width, true, start_share(run_of(width))).0 <= 0.0 {
            return self.alone(&regions.main, width, height);
        }
        self.divided(regions, width, height)
    }

    /// The main area alone, the whole width.
    #[inline(never)]
    fn alone(&self, main: &[Part], width: f32, height: f32) -> Div {
        div()
            .flex_row()
            .w(width)
            .h(height)
            .child(self.region(main, width, height))
    }

    /// The strip and the main area beside each other, the divider between them.
    ///
    /// The two panes are drawn HERE, before the splitter is built, and handed to it: the splitter draws a pane inside its own `build`,
    /// and in a debug build that function keeps a frame of about 54 KB, which put the whole drawing of the page below it (the cause of
    /// the stack overflow of a Windows main thread, 1 MB). Later drawings (after a drag) call the same functions again.
    #[inline(never)]
    fn divided(&self, regions: Regions, width: f32, height: f32) -> Div {
        let divider = self.divider(start_share(run_of(width)), run_of(width));
        let page = Arc::new(self.clone());
        let size = (width, height);
        let Regions { side, main } = regions;
        let ahead = (
            strip_pane(&page, &side, &divider, size),
            main_pane(&page, &main, &divider, size),
        );
        let (at_strip, at_main) = (divider.clone(), divider.clone());
        let (strip_page, main_page) = (Arc::clone(&page), page);
        let built = hand_over(ahead, || {
            divider.build(
                width,
                height,
                move || {
                    FIRST
                        .take()
                        .unwrap_or_else(|| strip_pane(&strip_page, &side, &at_strip, size))
                },
                move || {
                    SECOND
                        .take()
                        .unwrap_or_else(|| main_pane(&main_page, &main, &at_main, size))
                },
            )
        });
        div().w(width).h(height).child(built)
    }

    /// The splitter, its place kept with the window (any share; the divider drawn takes the limits of this width), reported on every move.
    #[inline(never)]
    fn divider(&self, share: f64, run: f32) -> Splitter {
        let name = crate::words::words(&self.ctx.locale).plain(DIVIDER);
        let kept = self.ctx.mounts.strip(&name, share);
        let (least, most) = limits(run);
        Splitter::new(&name, kept.position(), least, most, STEP)
            .id("fs-forms-side-split")
            .on_move(move |percent| kept.set(percent))
    }
}

/// The strip at the width the divider gives it now.
#[inline(never)]
fn strip_pane(page: &Page, parts: &[Part], at: &Splitter, (width, height): (f32, f32)) -> Div {
    let (side_w, _) = widths(width, true, at.position());
    page.region(parts, side_w, height).class("fs-forms-side")
}

/// The main area at the width the divider leaves it now.
#[inline(never)]
fn main_pane(page: &Page, parts: &[Part], at: &Splitter, (width, height): (f32, f32)) -> Div {
    let (_, main_w) = widths(width, true, at.position());
    page.region(parts, main_w, height)
}

thread_local! {
    /// The strip drawn ahead of the splitter, for the one call of the splitter's `build` that takes it (an element is not `Send`, so
    /// it cannot ride in the closure; the splitter draws its panes on this same thread, inside `build`).
    static FIRST: Cell<Option<Div>> = const { Cell::new(None) };
    /// The main area drawn ahead of the splitter, same as [`FIRST`].
    static SECOND: Cell<Option<Div>> = const { Cell::new(None) };
}

/// Puts the two panes drawn ahead where the splitter's first drawing takes them, runs `build`, and leaves nothing behind.
fn hand_over<T>((strip, main): (Div, Div), make: impl FnOnce() -> T) -> T {
    FIRST.set(Some(strip));
    SECOND.set(Some(main));
    let result = make();
    FIRST.set(None);
    SECOND.set(None);
    result
}
