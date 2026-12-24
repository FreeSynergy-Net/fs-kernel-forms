//! The strip of a `workbench` page over its divider: it is there only in a `workbench` with a strip, a drag moves it within the
//! limits.
//!
//! Pattern: none (tests; a page drawn in a headless tree, the pointer sent as the router of a window does).

use fs_components::blinc::layout::css_parser::Stylesheet;
use fs_components::blinc::layout::event_router::{EventRouter, MouseButton};
use fs_components::blinc::layout::prelude::RenderTree;
use fs_components_app::Surface as _;
use fs_components_widgets::states;
use fs_components_words::Localized as _;

use super::Page;
use super::strip::{LEAST_W, MIN_MAIN, SIDE_W, widths};
use crate::draw::mounts::tabs_tests::toolkit;
use crate::parts::Part;

const WIDE: f32 = 1000.0;
const HIGH: f32 = 600.0;
const GRIP: &str = "fs-forms-side-split-grip";

fn locked(name: &str, line: &str) -> Part {
    Part::Locked {
        name: name.into(),
        lines: vec![line.into()],
    }
}

fn page(frame: &str, parts: Vec<Part>) -> Page {
    toolkit();
    fs_components::blinc::theme::ThemeState::init_default();
    let ctx = crate::draw::place_tests::ctx();
    Page {
        labels: states::Labels::for_locale(&ctx.locale),
        watch: crate::frame_watch::FrameWatch::new(ctx.records.clone(), ctx.after_write.clone()),
        ctx,
        empty: String::new(),
        frame: frame.into(),
        parts,
    }
}

/// The page drawn with its own style sheet, as the window draws it.
fn tree_of(page: &Page, width: f32) -> RenderTree {
    let mut tree = RenderTree::from_element(&page.build(width, HIGH));
    tree.set_stylesheet(Stylesheet::parse(&page.styles()).expect("the sheet of the page"));
    tree.apply_all_stylesheet_styles();
    tree.compute_layout(width, HIGH);
    tree
}

fn parts() -> Vec<Part> {
    vec![locked("side", "a note"), locked("", "main")]
}

#[test]
fn the_divider_is_in_a_workbench_with_a_strip_and_nowhere_else() {
    let has = |frame: &str, parts: Vec<Part>| {
        tree_of(&page(frame, parts), WIDE)
            .query_by_id(GRIP)
            .is_some()
    };
    assert!(has("workbench", parts()));
    assert!(!has("detail-page", parts()), "another frame has no strip");
    assert!(
        !has("workbench", vec![locked("", "main")]),
        "no strip, no divider"
    );
}

#[test]
fn a_drag_moves_the_strip_and_never_below_the_least_width_nor_into_the_main_area() {
    let page = page("workbench", parts());
    let tree = tree_of(&page, WIDE);
    let kept = page.ctx.mounts.strip("", 0.0);
    let start = kept.position();
    let side = |at: f64| widths(WIDE, true, at).0;
    assert!((side(start) - SIDE_W).abs() < 0.01);
    let grip = tree.query_by_id(GRIP).expect("the grip");
    let b = tree.get_absolute_bounds(grip).expect("laid out");
    let (x, y) = (b.x + b.width / 2.0, b.y + b.height / 2.0);
    let mut router = EventRouter::new();
    let send = |tree: &mut RenderTree, events: Vec<(_, u32)>, at: (f32, f32)| {
        for (node, event) in events {
            let b = tree.get_absolute_bounds(node).expect("bounds");
            tree.dispatch_event_with_local(
                node,
                event,
                at.0,
                at.1,
                at.0 - b.x,
                at.1 - b.y,
                b.x,
                b.y,
                b.width,
                b.height,
            );
        }
    };
    let mut tree = tree;
    let events = router.on_mouse_move(&tree, x, y);
    send(&mut tree, events, (x, y));
    let events = router.on_mouse_down(&tree, x, y, MouseButton::Left);
    send(&mut tree, events, (x, y));
    // 100 px to the right: wider
    let events = router.on_mouse_move(&tree, x + 100.0, y);
    send(&mut tree, events, (x + 100.0, y));
    assert!(side(kept.position()) > SIDE_W + 50.0, "{}", kept.position());
    // far to the left: the least width, not less
    let events = router.on_mouse_move(&tree, x - 900.0, y);
    send(&mut tree, events, (x - 900.0, y));
    assert!(
        (side(kept.position()) - LEAST_W).abs() < 0.5,
        "{}",
        kept.position()
    );
    // far to the right: the main area keeps its least width
    let events = router.on_mouse_move(&tree, x + 900.0, y);
    send(&mut tree, events, (x + 900.0, y));
    let (_, main) = widths(WIDE, true, kept.position());
    assert!((main - MIN_MAIN).abs() < 0.5, "{main}");
    // the place is kept: the next drawing of the page starts there
    let again = tree_of(&page, WIDE);
    assert!(again.query_by_id(GRIP).is_some());
    assert!((page.ctx.mounts.strip("", 0.0).position() - kept.position()).abs() < f64::EPSILON);
}
