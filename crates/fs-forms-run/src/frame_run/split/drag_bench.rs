//! The speed of the split divider, measured headless: a split of a table (8 columns x 30 rows) and a detail pane in a layout tree, the
//! divider moved 100 times by 4 px, the way a drag moves it (the position of the splitter, then one frame: what asked to be drawn
//! again is drawn, the layout runs). No graphics adapter; the numbers are layout and build time, not GPU time. `-- --nocapture`
//! prints them.
//!
//! Pattern: none (tests; the real frame mounted by the real registry, a counting `DrawChild`).

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use fs_components::blinc::layout::div::{Div, div};
use fs_components::blinc::layout::event_router::{EventRouter, MouseButton};
use fs_components::blinc::layout::prelude::RenderTree;
use fs_components::blinc::layout::text;
use fs_components_widgets::{Column, ColumnWidth, ListPosition, ListView, Row, RowSource};

use super::MountedSplit;
use crate::SourceId;
use crate::draw::Ctx;
use crate::draw::mounts::tabs_tests::toolkit;
use crate::draw::place_tests::ctx as tests_ctx;
use crate::frame_run::{DrawChild, FramePart, MountedFrame};
use crate::parts::Part;
use crate::place_info::{PlaceInfo, from_set};

const ELEM: &str = "frame:installer/split";
pub(super) const WIDTH: f32 = 1000.0;
const HEIGHT: f32 = 640.0;
const COLUMNS: usize = 8;
const ROWS: usize = 30;
pub(super) const MOVES: usize = 100;
pub(super) const STEP_PIXELS: f32 = 4.0;

/// What one move cost, counted by the fixture.
#[derive(Default)]
pub(super) struct Counts {
    /// How often the builder of pane 0 (the table) and pane 1 (the detail) ran.
    pub(super) panes: [AtomicUsize; 2],
    /// The cells of the rows the table asked its source for: each is one `fit_cell` measure at least.
    pub(super) cells: AtomicUsize,
}

impl Counts {
    pub(super) fn take(&self) -> (usize, usize, usize) {
        (
            self.panes[0].swap(0, Ordering::Relaxed),
            self.panes[1].swap(0, Ordering::Relaxed),
            self.cells.swap(0, Ordering::Relaxed),
        )
    }
}

/// 30 rows of 8 cells with texts of different length, so that some are cut at every width.
struct Table(Arc<Counts>);

impl RowSource for Table {
    fn count(&self) -> usize {
        ROWS
    }

    fn rows(&self, first: usize, limit: usize) -> Result<Vec<Row>, String> {
        let rows: Vec<Row> = (first..(first + limit).min(ROWS))
            .map(|r| {
                let cells = (0..COLUMNS)
                    .map(|c| format!("package-{r}-column-{c} {}", "text ".repeat((r + c) % 5)))
                    .collect();
                Row::new(format!("k{r}"), cells)
            })
            .collect();
        self.0
            .cells
            .fetch_add(rows.len() * COLUMNS, Ordering::Relaxed);
        Ok(rows)
    }
}

fn pane(name: &str) -> Part {
    pane_with(name, PlaceInfo::default())
}

pub(super) fn pane_with(name: &str, info: PlaceInfo) -> Part {
    Part::Block {
        name: Some(name.to_owned()),
        place: "pane".to_owned(),
        elem: format!("block:installer/{name}"),
        block: name.to_owned(),
        source: SourceId::UNSAID,
        title: None,
        text: None,
        info,
    }
}

/// The child painter of the fixture: the table for the list, a column of texts for the detail.
pub(super) fn painter(counts: &Arc<Counts>, with_table: bool) -> DrawChild {
    let counts = counts.clone();
    let position = ListPosition::new();
    Arc::new(move |part, width, height| {
        let Part::Block { name, .. } = part else {
            return div();
        };
        if name.as_deref() == Some("list") && !with_table {
            counts.panes[0].fetch_add(1, Ordering::Relaxed);
            return div().w(width).h(height);
        }
        if name.as_deref() == Some("list") {
            counts.panes[0].fetch_add(1, Ordering::Relaxed);
            let columns = (0..COLUMNS)
                .map(|c| Column::new(format!("Column {c}"), ColumnWidth::Share(1.0)))
                .collect();
            let list = ListView::new(columns, Arc::new(Table(counts.clone())))
                .named("bench-list")
                .position(&position);
            return div().w(width).h(height).child(list.build(width, height));
        }
        counts.panes[1].fetch_add(1, Ordering::Relaxed);
        (0..12).fold(div().w(width).h(height).flex_col(), |page, line| {
            page.child(text(format!("Detail line {line}: a record of the package")))
        })
    })
}

/// The split of the installer's sources page, mounted and laid out.
pub(super) struct Bench {
    pub(super) tree: RenderTree,
    pub(super) divider: fs_components_widgets::splitter::Splitter,
    pub(super) counts: Arc<Counts>,
    router: EventRouter,
    at: (f32, f32),
    _keep: Div,
}

impl Bench {
    pub(super) fn new(with_table: bool) -> Self {
        let counts = Arc::new(Counts::default());
        let painter = painter(&counts, with_table);
        Self::of(&tests_ctx(), &painter, counts)
    }

    /// The split drawn by `painter` for the panes `list` and `detail`.
    pub(super) fn of(ctx: &Ctx, painter: &DrawChild, counts: Arc<Counts>) -> Self {
        Self::with_panes(ctx, painter, counts, &[pane("list"), pane("detail")])
    }

    /// The same split with the given panes (the first two, `list` and `detail`, with limits of their own).
    pub(super) fn with_panes(
        ctx: &Ctx,
        painter: &DrawChild,
        counts: Arc<Counts>,
        children: &[Part],
    ) -> Self {
        toolkit();
        fs_components::blinc::theme::ThemeState::init_default();
        fs_components_widgets::live::set_min_gap_ms(0);
        fs_components::blinc::core::reactive::set_stateful_deps_notifier(|ids| {
            fs_components::blinc::layout::check_stateful_deps(ids);
        });
        fs_components::blinc::layout::init_text_measurer();
        let info = from_set([("axis", "row"), ("sizes", "60 40")]);
        let part = FramePart {
            elem: ELEM,
            active: None,
            info: &info,
            children,
        };
        let mounted = MountedSplit::of(&part, ctx);
        let drawn = mounted.draw(&part, ctx, (WIDTH, HEIGHT), painter);
        let mut tree = RenderTree::from_element(&drawn);
        tree.compute_layout(WIDTH, HEIGHT);
        let split = mounted.dividers.first().cloned().expect("a divider");
        let grip = tree
            .query_by_id("frame:installer/split-0-grip")
            .expect("the grip of the divider");
        let bounds = tree.get_absolute_bounds(grip).expect("laid out");
        let at = (
            bounds.x + bounds.width / 2.0,
            bounds.y + bounds.height / 2.0,
        );
        let mut bench = Self {
            tree,
            divider: split,
            counts,
            router: EventRouter::new(),
            at,
            _keep: drawn,
        };
        let events = bench.router.on_mouse_move(&bench.tree, at.0, at.1);
        bench.send(events, at);
        let events = bench
            .router
            .on_mouse_down(&bench.tree, at.0, at.1, MouseButton::Left);
        bench.send(events, at);
        bench.frame();
        bench.counts.take();
        bench
    }

    /// What a window does with the events of the router: each goes to its element with the pointer and the element's rectangle.
    fn send(
        &mut self,
        events: Vec<(fs_components::blinc::layout::LayoutNodeId, u32)>,
        (x, y): (f32, f32),
    ) {
        for (node, event) in events {
            match self.tree.get_absolute_bounds(node) {
                Some(b) => self.tree.dispatch_event_with_local(
                    node,
                    event,
                    x,
                    y,
                    x - b.x,
                    y - b.y,
                    b.x,
                    b.y,
                    b.width,
                    b.height,
                ),
                None => self.tree.dispatch_event(node, event, x, y),
            }
        }
    }

    /// One frame of the window: what asked to be drawn again is drawn again, then the layout runs.
    pub(super) fn frame(&mut self) {
        let updates = self.tree.take_pending_property_updates();
        self.tree.apply_partial_property_updates(updates);
        self.tree.process_pending_subtree_rebuilds_routed(None);
        self.tree.compute_layout(WIDTH, HEIGHT);
    }

    /// Move the pointer by `pixels` (positive = right) with the divider held, as a drag does, and draw the frame.
    pub(super) fn drag_by(&mut self, pixels: f32) {
        self.at.0 += pixels;
        let events = self.router.on_mouse_move(&self.tree, self.at.0, self.at.1);
        self.send(events, self.at);
        self.frame();
    }

    /// Let the divider go: the panes are drawn at the size they have.
    pub(super) fn release(&mut self) {
        let events = self
            .router
            .on_mouse_up(&self.tree, self.at.0, self.at.1, MouseButton::Left);
        self.send(events, self.at);
        self.frame();
    }
}
