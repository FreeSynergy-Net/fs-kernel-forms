//! The rows of the pane limits (cut pane limits, rulings): the divider honours `min-*`/`max-*` while dragging, clamps at load and on a
//! resize, clamps to the first pane's minimum when the minima do not fit, and a `%` limit follows the window.
//!
//! Pattern: none (tests).

use super::drag_bench::{Bench, Counts, STEP_PIXELS, WIDTH, painter, pane_with};
use super::limits::{PaneLimit, range};
use crate::draw::place_tests::ctx as tests_ctx;
use crate::place_info::from_set;
use fs_forms_layout::{Length, Overflow};
use std::sync::Arc;

const BAR: f64 = 8.0;

fn limit(min: Option<Length>, max: Option<Length>) -> PaneLimit {
    PaneLimit {
        min,
        max,
        overflow: None,
    }
}

#[test]
fn without_limits_a_pane_keeps_ten_percent() {
    let (low, high) = range(
        &[PaneLimit::default(), PaneLimit::default()],
        0,
        1000.0,
        1000.0,
        BAR,
    );
    assert!(
        (low - 10.0).abs() < 1e-9 && (high - 90.0).abs() < 1e-9,
        "{low} {high}"
    );
}

#[test]
fn a_minimum_and_a_maximum_bound_the_divider() {
    let panes = [
        limit(Some(Length::Px(300.0)), Some(Length::Px(600.0))),
        PaneLimit::default(),
    ];
    let (low, high) = range(&panes, 0, 1000.0, 1000.0, BAR);
    assert!(
        (low - 30.0).abs() < 1e-9 && (high - 60.0).abs() < 1e-9,
        "{low} {high}"
    );
}

#[test]
fn the_minimum_of_the_second_pane_bounds_it_from_the_other_side() {
    let panes = [
        PaneLimit::default(),
        limit(Some(Length::Percent(40.0)), None),
    ];
    let (_, high) = range(&panes, 0, 1000.0, 1000.0, BAR);
    assert!((high - 60.0).abs() < 1e-9, "{high}");
}

#[test]
fn minima_that_do_not_fit_clamp_to_the_first_panes_minimum() {
    let panes = [
        limit(Some(Length::Px(700.0)), None),
        limit(Some(Length::Px(700.0)), None),
    ];
    let (low, high) = range(&panes, 0, 1000.0, 1000.0, BAR);
    assert!(
        (low - 70.0).abs() < 1e-9 && (high - 70.0).abs() < 1e-9,
        "{low} {high}"
    );
}

#[test]
fn a_percent_limit_follows_the_size_of_the_frame() {
    let panes = [
        limit(Some(Length::Percent(25.0)), None),
        PaneLimit::default(),
    ];
    let (wide, _) = range(&panes, 0, 1000.0, 1000.0, BAR);
    let (narrow, _) = range(&panes, 0, 500.0, 500.0, BAR);
    // 25 % of the frame is 250 px of 1000 and 125 px of 500: the share of the run stays 25 %
    assert!((wide - 25.0).abs() < 1e-9 && (narrow - 25.0).abs() < 1e-9);
    // an em limit is a fixed size: it is a bigger share of a smaller run
    let em = [limit(Some(Length::Em(20.0)), None), PaneLimit::default()];
    let (large, _) = range(&em, 0, 1000.0, 1000.0, BAR);
    let (small, _) = range(&em, 0, 500.0, 500.0, BAR);
    assert!(small > large, "{small} {large}");
}

#[test]
fn a_limit_never_goes_below_the_safety_floor() {
    let panes = [limit(Some(Length::Px(1.0)), None), PaneLimit::default()];
    let (low, _) = range(&panes, 0, 1000.0, 1000.0, BAR);
    assert!(low >= 2.4 - 1e-9, "{low}");
}

fn bench(list: &[(&str, &str)]) -> Bench {
    let counts = Arc::new(Counts::default());
    let painter = painter(&counts, true);
    let children = vec![
        pane_with("list", from_set(list.iter().copied())),
        pane_with("detail", from_set([])),
    ];
    Bench::with_panes(&tests_ctx(), &painter, counts, &children)
}

#[test]
fn dragging_left_stops_at_the_minimum_of_the_pane() {
    // the divider starts at 50 %: 100 moves of 4 px to the left would take it far below the 400 px minimum
    let mut bench = bench(&[("min-width", "400px")]);
    for _ in 0..100 {
        bench.drag_by(-STEP_PIXELS);
    }
    let first = (f64::from(WIDTH) - 8.0) * bench.divider.position() / 100.0;
    assert!(first >= 399.0, "the first pane is {first} px");
}

fn first_width(bench: &Bench) -> f32 {
    let node = bench
        .tree
        .query_by_id("frame:installer/split-0-first")
        .expect("the first pane");
    bench.tree.get_bounds(node).expect("laid out").width
}

#[test]
fn dragging_right_stops_at_the_maximum_of_the_pane() {
    let mut bench = bench(&[("max-width", "30%")]);
    for _ in 0..200 {
        bench.drag_by(STEP_PIXELS);
    }
    bench.release();
    let width = first_width(&bench);
    assert!((width - 300.0).abs() < 0.6, "the first pane is {width} px");
}

#[test]
fn a_stored_position_that_breaks_a_limit_is_clamped_at_load_and_the_pane_shows_it() {
    // sizes say 50/50, the limit says at least 700 px: the drawn first pane is 700 px, not refused
    let mut bench = bench(&[("min-width", "700px")]);
    bench.release();
    let width = first_width(&bench);
    assert!((width - 700.0).abs() < 0.6, "{width} px");
}

#[test]
fn overflow_words_of_a_pane_are_read() {
    let info = from_set([("overflow", "scroll")]);
    let part = pane_with("list", info);
    let read = PaneLimit::of(&part, super::Axis::Row);
    assert_eq!(read.overflow, Some(Overflow::Scroll));
}
