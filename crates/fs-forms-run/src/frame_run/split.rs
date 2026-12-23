//! The frame `split`: its panes beside each other (`axis = "row"`, the default) or one above the other (`"column"`), a movable
//! divider between each two. `sizes` gives one number per pane (`"35 65"`), without it the panes are even. A split of more than two
//! panes is a chain: the first pane, and a split of the others. Each pane scrolls by itself. The divider is the `splitter` of
//! `fs-components`; where it stands is kept with the page, not beyond it.
//!
//! Pattern: Mediator (the splitter of `fs-components` and the page's drawing of a child brought together); nothing is painted here.

use std::sync::{Arc, Mutex};

use fs_components::blinc::layout::div::{Div, div};
use fs_components::blinc::layout::widgets::scroll::{Scroll, ScrollPhysics};
use fs_components_widgets::named_children::Keyed;
use fs_components_widgets::splitter::{self, Splitter};
use fs_forms_layout::{FrameDoc, Overflow};

use self::limits::PaneLimit;
use super::{DrawChild, FramePart, FrameRun, MountedFrame, set_of};
use crate::draw::Ctx;
use crate::parts::Part;
use crate::view::Coded;

/// A split with fewer than two panes is no split.
const TWO_PANES: &str = "frame-split-two-panes";
/// The notice for an `axis` word that is neither `row` nor `column`.
const UNKNOWN_AXIS: &str = "frame-axis-unknown";
/// The notice for `sizes` that do not give every pane one number.
const UNREADABLE_SIZES: &str = "frame-sizes-unreadable";
/// The name of a divider, for who cannot see it.
const DIVIDER: &str = "frame-split-divider";

/// The thickness of the splitter's divider (`view::BAR` there, 8 px; the module does not export it).
const BAR: f32 = 8.0;
/// One press of an arrow key, in percent.
const STEP: f64 = 5.0;

/// Along which line the panes stand.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Axis {
    Row,
    Column,
}

impl Axis {
    /// The axis of the word `axis`; `None` = a word nobody knows.
    fn of(word: Option<&str>) -> Option<Self> {
        match word {
            None | Some("row") => Some(Self::Row),
            Some("column") => Some(Self::Column),
            Some(_) => None,
        }
    }

    /// A divider at `share` percent that can be moved between `least` and `most` percent.
    fn divider(self, name: &str, share: f64, (least, most): (f64, f64)) -> Splitter {
        let make = match self {
            Self::Row => Splitter::new,
            Self::Column => Splitter::stacked,
        };
        make(name, share, least, most, STEP)
    }

    /// `(width, height)` as `(along the axis, across it)`, and back.
    fn turn(self, (a, b): (f32, f32)) -> (f32, f32) {
        match self {
            Self::Row => (a, b),
            Self::Column => (b, a),
        }
    }
}

/// How much of the frame each pane gets: one positive weight per pane.
#[derive(Clone, Debug, PartialEq)]
struct Shares(Vec<f64>);

impl Shares {
    fn even(panes: usize) -> Self {
        Self(vec![1.0; panes])
    }

    /// The weights of `text`; `None` unless it gives exactly `panes` positive numbers.
    fn read(text: &str, panes: usize) -> Option<Self> {
        let all: Vec<f64> = text
            .split_whitespace()
            .map(|w| w.parse().ok().filter(|n: &f64| n.is_finite() && *n > 0.0))
            .collect::<Option<_>>()?;
        (all.len() == panes).then_some(Self(all))
    }

    /// The share of pane `n` in what is left for it and the panes after it, in percent: where its divider stands.
    fn of_rest(&self, n: usize) -> f64 {
        let rest: f64 = self.0.iter().skip(n).sum();
        self.0.get(n).map_or(0.0, |own| own / rest * 100.0)
    }
}

/// The object of the frame `split`.
pub(super) struct SplitRun;

impl Keyed for SplitRun {
    fn key(&self) -> &'static str {
        "split"
    }
}

impl FrameRun for SplitRun {
    fn fills(&self) -> bool {
        true
    }

    fn locks(&self, frame: &FrameDoc) -> Vec<Coded> {
        if frame.children.len() < 2 {
            return vec![Coded::new(TWO_PANES)];
        }
        Vec::new()
    }

    fn notices(&self, frame: &FrameDoc) -> Vec<Coded> {
        let mut out = Vec::new();
        if let Some(word) = set_of(frame, "axis").filter(|w| Axis::of(Some(w)).is_none()) {
            out.push(Coded::new(UNKNOWN_AXIS).with("axis", word));
        }
        let panes = frame.children.len();
        if let Some(text) = set_of(frame, "sizes").filter(|t| Shares::read(t, panes).is_none()) {
            out.push(Coded::new(UNREADABLE_SIZES).with("sizes", text));
        }
        out
    }

    fn styles(&self) -> String {
        splitter::STYLES.to_owned()
    }

    fn mount(&self, frame: &FramePart<'_>, ctx: &Ctx) -> Option<Arc<dyn MountedFrame>> {
        Some(Arc::new(MountedSplit::of(frame, ctx)))
    }
}

struct MountedSplit {
    axis: Axis,
    /// Where each divider stands, kept across drawings.
    dividers: Vec<Splitter>,
    limits: Vec<PaneLimit>,
    name: String,
    elem: String,
    scrolls: Vec<Arc<Mutex<ScrollPhysics>>>,
}

impl MountedSplit {
    /// The dividers and the scroll states of `frame`, at the places its `sizes` say.
    fn of(frame: &FramePart<'_>, ctx: &Ctx) -> Self {
        let panes = frame.children.len();
        let axis = Axis::of(frame.info.option("axis")).unwrap_or(Axis::Row);
        let shares = frame
            .info
            .option("sizes")
            .and_then(|t| Shares::read(t, panes))
            .unwrap_or_else(|| Shares::even(panes));
        let name = crate::words::words(&ctx.locale).plain(DIVIDER);
        // These keep where each divider stands (any share from 0 to 100); the dividers that are drawn take the limits of the
        // panes for the size they are drawn in, and report every move here.
        let dividers = (0..panes.saturating_sub(1))
            .map(|n| axis.divider(&name, shares.of_rest(n), (0.0, 100.0)))
            .collect();
        let limits = frame
            .children
            .iter()
            .map(|c| PaneLimit::of(c, axis))
            .collect();
        let scrolls = (0..panes)
            .map(|_| Arc::new(Mutex::new(ScrollPhysics::default())))
            .collect();
        Self {
            axis,
            dividers,
            limits,
            name,
            elem: frame.elem.to_owned(),
            scrolls,
        }
    }
}

/// The first pane of `divider` in a run of `run` pixels: the same sum as the splitter's own, at the position it has NOW.
fn first_of(divider: &Splitter, run: f32) -> f32 {
    #[allow(clippy::cast_possible_truncation)]
    let first = run * (divider.position() / 100.0) as f32;
    first.max(0.0)
}

/// One drawing of a split: what the closures of the splitters keep, so a moved divider can draw its panes again.
struct Drawing {
    axis: Axis,
    /// Where the dividers stand (see `MountedSplit`).
    dividers: Vec<Splitter>,
    limits: Vec<PaneLimit>,
    name: String,
    elem: String,
    /// The length of the whole frame along the axis: what a `%` limit is a share of.
    whole: f64,
    scrolls: Vec<Arc<Mutex<ScrollPhysics>>>,
    panes: Vec<Part>,
    child: DrawChild,
}

impl Drawing {
    /// Pane `n` in `along` x `across`, scrolling by itself.
    fn pane(&self, n: usize, along: f32, across: f32) -> Div {
        let (width, height) = self.axis.turn((along, across));
        let (Some(part), Some(scroll)) = (self.panes.get(n), self.scrolls.get(n)) else {
            return div();
        };
        let overflow = self.limits.get(n).and_then(|l| l.overflow);
        let scroll = Scroll::with_physics(scroll.clone());
        let scroll = match overflow {
            Some(Overflow::Scroll) => scroll.scrollbar_always(),
            Some(Overflow::Hidden) => scroll.scrollbar_hidden(),
            _ => scroll.scrollbar_auto(),
        };
        div().w(width).h(height).child(
            scroll
                .w(width)
                .h(height)
                .content((self.child)(part, width, height)),
        )
    }

    /// The panes from `n` on, in `along` x `across`.
    fn from(self: Arc<Self>, n: usize, along: f32, across: f32) -> Div {
        let Some(kept) = self.dividers.get(n).cloned() else {
            return self.pane(n, along, across);
        };
        let run = (along - BAR).max(1.0);
        // The limits of the panes make the range of this divider for THIS run: a window resize draws again and clamps a `%` limit,
        // a position that now breaks a limit is clamped, never refused.
        let range = limits::range(&self.limits, n, f64::from(run), self.whole, f64::from(BAR));
        let divider = self
            .axis
            .divider(&self.name, kept.position(), range)
            .id(&format!("{}-{n}", self.elem))
            .on_move({
                let kept = kept.clone();
                move |percent| kept.set(percent)
            });
        let (one, rest) = (self.clone(), self.clone());
        let (at_one, at_rest) = (divider.clone(), divider.clone());
        let built = divider.build(
            along,
            across,
            move || one.pane(n, first_of(&at_one, run), across),
            move || {
                let left = (run - first_of(&at_rest, run)).max(0.0);
                rest.clone().from(n + 1, left, across)
            },
        );
        let (width, height) = self.axis.turn((along, across));
        div().w(width).h(height).child(built)
    }
}

impl MountedFrame for MountedSplit {
    fn draw(&self, frame: &FramePart<'_>, _ctx: &Ctx, size: (f32, f32), child: &DrawChild) -> Div {
        let (along, across) = self.axis.turn(size);
        Arc::new(Drawing {
            axis: self.axis,
            dividers: self.dividers.clone(),
            limits: self.limits.clone(),
            name: self.name.clone(),
            elem: self.elem.clone(),
            whole: f64::from(along),
            scrolls: self.scrolls.clone(),
            panes: frame.children.to_vec(),
            child: child.clone(),
        })
        .from(0, along, across)
    }
}

#[cfg(test)]
mod drag_bench;
#[cfg(test)]
mod drag_rows;
mod limits;
#[cfg(test)]
mod limits_rows;
#[cfg(test)]
mod real_block_bench;
#[cfg(test)]
mod tests;
