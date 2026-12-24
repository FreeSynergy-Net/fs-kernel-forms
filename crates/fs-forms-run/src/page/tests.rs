//! The rule of the regions of a page, without a window.
//!
//! Pattern: Specification (a pure function over example parts).

use super::split;
use super::strip::{BAR, LEAST_W, MIN_MAIN, SIDE_W, limits, run_of, start_share, widths};
use crate::parts::Part;

fn block(place: &str) -> Part {
    Part::Block {
        name: None,
        source: crate::SourceId::UNSAID,
        place: place.to_owned(),
        block: "board".to_owned(),
        title: None,
        text: None,
        elem: String::new(),
        info: crate::place_info::PlaceInfo::default(),
    }
}

#[test]
fn in_a_workbench_the_side_goes_beside_the_main_area_and_the_order_is_kept() {
    let parts = [block("main"), block("side"), block("detail")];
    let r = split("workbench", &parts);
    assert_eq!(r.side, vec![block("side")]);
    assert_eq!(r.main, vec![block("main"), block("detail")]);
}

#[test]
fn a_locked_side_stays_in_the_strip_and_another_frame_has_no_strip() {
    let locked = Part::Locked {
        name: "side".into(),
        lines: vec!["x".into()],
    };
    assert_eq!(
        split("workbench", std::slice::from_ref(&locked)).side,
        vec![locked.clone()]
    );
    let r = split("detail-page", &[block("side"), locked]);
    assert_eq!(r.side, Vec::<Part>::new());
    assert_eq!(r.main.len(), 2);
}

#[test]
fn the_strip_starts_at_its_width_and_gives_way_in_a_narrow_window_and_the_widths_add_up() {
    assert_eq!(widths(1000.0, false, 20.0), (0.0, 1000.0));
    let start = start_share(run_of(1000.0));
    let (side, main) = widths(1000.0, true, start);
    assert!((side - SIDE_W).abs() < 0.01, "{side}");
    assert!((side + main + BAR - 1000.0).abs() < 0.01);
    // a window that has room for the main area and a strip of less than the start width squeezes the strip
    let (side, main) = widths(450.0, true, start_share(run_of(450.0)));
    assert!((main - MIN_MAIN).abs() < 0.01 && (side + main + BAR - 450.0).abs() < 0.01);
    // no room for both: no strip, the main area has the whole window
    assert_eq!(
        widths(300.0, true, start_share(run_of(300.0))),
        (0.0, 300.0)
    );
}

#[test]
fn a_share_the_person_sets_is_held_to_the_least_strip_and_the_least_main_area() {
    let run = run_of(1000.0);
    let (least, most) = limits(run);
    let (side, _) = widths(1000.0, true, 0.0);
    assert!((side - LEAST_W).abs() < 0.01, "{side}");
    let (side, main) = widths(1000.0, true, 100.0);
    assert!(
        (main - MIN_MAIN).abs() < 0.01 && side > SIDE_W,
        "{side} {main}"
    );
    assert!(least < start_share(run) && start_share(run) < most);
}
