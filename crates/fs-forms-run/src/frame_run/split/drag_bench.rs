//! The speed of the split divider, measured headless: a split of a table (8 columns x 30 rows) and a detail pane in a layout tree, the
//! divider moved 100 times by 4 px, the way a drag moves it (the position of the splitter, then one frame: what asked to be drawn
//! again is drawn, the layout runs). No graphics adapter; the numbers are layout and build time, not GPU time. `-- --nocapture`
//! prints them.
//!
//! Pattern: none (tests; the real frame mounted by the real registry, a counting `DrawChild`).

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Instant;

use fs_components::blinc::layout::div::{Div, div};
use fs_components::blinc::layout::prelude::RenderTree;
use fs_components::blinc::layout::text;
use fs_components_widgets::{Column, ColumnWidth, ListPosition, ListView, Row, RowSource};

use super::MountedSplit;
use crate::SourceId;
use crate::draw::mounts::tabs_tests::toolkit;
use crate::draw::place_tests::ctx as tests_ctx;
use crate::frame_run::{DrawChild, FramePart, MountedFrame};
use crate::parts::Part;
use crate::place_info::{PlaceInfo, from_set};

const ELEM: &str = "frame:installer/split";
const WIDTH: f32 = 1000.0;
const HEIGHT: f32 = 640.0;
const COLUMNS: usize = 8;
const ROWS: usize = 30;
const MOVES: usize = 100;
const STEP_PIXELS: f64 = 4.0;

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
    Part::Block {
        name: Some(name.to_owned()),
        place: "pane".to_owned(),
        elem: format!("block:installer/{name}"),
        block: name.to_owned(),
        source: SourceId::UNSAID,
        title: None,
        text: None,
        info: PlaceInfo::default(),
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
    _keep: Div,
}

impl Bench {
    pub(super) fn new(with_table: bool) -> Self {
        toolkit();
        fs_components::blinc::theme::ThemeState::init_default();
        fs_components_widgets::live::set_min_gap_ms(0);
        fs_components::blinc::core::reactive::set_stateful_deps_notifier(|ids| {
            fs_components::blinc::layout::check_stateful_deps(ids);
        });
        fs_components::blinc::layout::init_text_measurer();
        let ctx = tests_ctx();
        let info = from_set([("axis", "row"), ("sizes", "60 40")]);
        let children = vec![pane("list"), pane("detail")];
        let part = FramePart {
            elem: ELEM,
            active: None,
            info: &info,
            children: &children,
        };
        let mounted = MountedSplit::of(&part, &ctx);
        let counts = Arc::new(Counts::default());
        let drawn = mounted.draw(&part, &ctx, (WIDTH, HEIGHT), &painter(&counts, with_table));
        let mut tree = RenderTree::from_element(&drawn);
        tree.compute_layout(WIDTH, HEIGHT);
        let split = mounted.dividers.first().cloned().expect("a divider");
        Self {
            tree,
            divider: split,
            counts,
            _keep: drawn,
        }
    }

    /// One frame of the window: what asked to be drawn again is drawn again, then the layout runs.
    pub(super) fn frame(&mut self) {
        let updates = self.tree.take_pending_property_updates();
        self.tree.apply_partial_property_updates(updates);
        self.tree.process_pending_subtree_rebuilds_routed(None);
        self.tree.compute_layout(WIDTH, HEIGHT);
    }

    /// Move the divider by `pixels` (positive = right) as the drag handler does, and draw the frame.
    pub(super) fn drag_by(&mut self, pixels: f64) {
        let run = f64::from(WIDTH - super::BAR);
        self.divider
            .set(self.divider.position() + pixels / run * 100.0);
        self.frame();
    }
}

fn percentile(sorted: &[f64], share: f64) -> f64 {
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let at = ((sorted.len() as f64 * share).ceil() as usize).clamp(1, sorted.len()) - 1;
    sorted[at]
}

/// The moves of a drag; the wall time of each in ms (sorted) and the sum of what ran: table builds, detail builds, cells.
fn drag(bench: &mut Bench) -> (Vec<f64>, (usize, usize, usize)) {
    bench.counts.take();
    let (mut times, mut sum) = (Vec::new(), (0, 0, 0));
    for n in 0..MOVES {
        let step = if n % 2 == 0 {
            STEP_PIXELS
        } else {
            -STEP_PIXELS
        };
        let start = Instant::now();
        bench.drag_by(step);
        times.push(start.elapsed().as_secs_f64() * 1000.0);
        let (table, detail, cells) = bench.counts.take();
        // a move draws at most the two panes of the divider: never the frame again, never a pane twice
        assert!(
            table <= 1 && detail <= 1,
            "{table} table, {detail} detail builds in one move"
        );
        sum = (sum.0 + table, sum.1 + detail, sum.2 + cells);
    }
    times.sort_by(f64::total_cmp);
    (times, sum)
}

/// Prints the numbers of the CHANGELOG: `cargo test -p fs-forms-run --lib drag_speed -- --nocapture`.
#[test]
fn drag_speed_of_the_split_divider() {
    for (what, with_table) in [("table + detail", true), ("empty list + detail", false)] {
        let (times, sum) = drag(&mut Bench::new(with_table));
        #[allow(clippy::cast_precision_loss)]
        let per = |n: usize| n as f64 / MOVES as f64;
        println!(
            "DRAG-BENCH ({what}) {MOVES} moves of {STEP_PIXELS} px: median {:.3} ms, p95 {:.3} ms per move; per move: list builds {:.2}, detail builds {:.2}, cells asked of the source {:.1}",
            percentile(&times, 0.5),
            percentile(&times, 0.95),
            per(sum.0),
            per(sum.1),
            per(sum.2)
        );
    }
}

#[test]
fn a_drag_move_builds_the_two_panes_once_each_and_nothing_else() {
    let (_, sum) = drag(&mut Bench::new(true));
    assert_eq!(sum.0, MOVES, "the list is built once per move");
    assert_eq!(sum.1, MOVES, "the detail is built once per move");
}

#[test]
fn after_a_drag_each_pane_shows_its_final_size() {
    let mut bench = Bench::new(true);
    for _ in 0..10 {
        bench.drag_by(STEP_PIXELS);
    }
    let run = WIDTH - super::BAR;
    #[allow(clippy::cast_possible_truncation)]
    let first = run * (bench.divider.position() / 100.0) as f32;
    for (id, expected) in [
        ("frame:installer/split-0-first", first),
        ("frame:installer/split-0-second", run - first),
    ] {
        let node = bench.tree.query_by_id(id).unwrap_or_else(|| panic!("{id}"));
        let width = bench.tree.get_bounds(node).expect("laid out").width;
        assert!(
            (width - expected).abs() < 0.6,
            "{id}: {width} px, the divider says {expected} px"
        );
    }
}
