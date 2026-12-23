//! The rows over the drag fixture of `drag_bench`: the numbers of the CHANGELOG, a move builds each pane at most once, after a drag
//! each pane shows its final size.
//!
//! Pattern: none (tests).

use fs_kernel_types::Monotonic;

use super::drag_bench::{Bench, MOVES, STEP_PIXELS, WIDTH};

fn percentile(sorted: &[f64], percent: usize) -> f64 {
    sorted[(sorted.len() * percent)
        .div_ceil(100)
        .clamp(1, sorted.len())
        - 1]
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
        let start = fs_kernel_types::SystemMonotonic::start();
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
            percentile(&times, 50),
            percentile(&times, 95),
            per(sum.0),
            per(sum.1),
            per(sum.2)
        );
    }
}

#[test]
fn a_drag_move_builds_the_two_panes_once_each_and_nothing_else() {
    let (_, sum) = drag(&mut Bench::new(true));
    assert!(sum.0 <= MOVES, "the list is built once per move at most");
    assert!(sum.1 <= MOVES, "the detail is built once per move at most");
}

#[test]
fn after_a_drag_each_pane_shows_its_final_size() {
    let mut bench = Bench::new(true);
    for _ in 0..10 {
        bench.drag_by(STEP_PIXELS);
    }
    bench.release();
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
