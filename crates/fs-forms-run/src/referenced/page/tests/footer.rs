//! The footer of the detail page keeps to the pane: the yes and the no of the step stand inside the pane however many names the
//! step lists, and a long sentence of the result wraps at the width of the pane.
//!
//! Pattern: none (tests; the layout is computed, no window and no graphics adapter is needed).

use fs_components::blinc::layout::prelude::RenderTree;

use super::*;

/// A port whose install brings `names` other packages.
struct Bringing {
    names: usize,
}

impl ReferencedActions for Bringing {
    fn actions(&self, _of: &TargetType, _record: &RecordId) -> Vec<ReferencedAction> {
        let all = (0..self.names).map(|n| {
            let name = format!("fs-companion-{n}");
            Companion::new(RecordId::parse(&name).expect("an id"), line(&name))
        });
        vec![
            ReferencedAction::enabled(
                line("Install"),
                Arc::new(|_: &Companions| crate::accepted()),
            )
            .bringing(Companions::new(all)),
        ]
    }
}

/// The page built at `width` x `height`, laid out.
fn laid_out(page: &ReferencedPage, width: f32, height: f32) -> RenderTree {
    fs_components::blinc::theme::ThemeState::init_default();
    crate::draw::mounts::tabs_tests::toolkit();
    let element = page.build(width, height);
    let mut tree = RenderTree::from_element(&element);
    tree.compute_layout(width, height);
    tree
}

#[test]
fn the_yes_and_the_no_of_the_step_stand_inside_the_pane_with_many_names() {
    let page = mounted(Arc::new(Bringing { names: 30 }));
    let (invoke, round) = first_enabled(&page);
    let (groups, _) = page.groups();
    let action = &groups[0].actions[0];
    ask(
        &page.state,
        round,
        0,
        action.brings().expect("brings"),
        &invoke,
        action,
    );
    let (width, height) = (600.0, 420.0);
    let tree = laid_out(&page, width, height);
    for id in ["referenced-actions", "referenced-yes", "referenced-no"] {
        let node = tree.query_by_id(id).unwrap_or_else(|| panic!("{id} drawn"));
        let at = tree.get_absolute_bounds(node).expect("its bounds");
        assert!(
            at.y >= 0.0 && at.y + at.height <= height,
            "{id} is not inside the pane: {at:?}"
        );
    }
    // one consent: the first button is not drawn beside the step
    assert!(tree.query_by_id("referenced-0-0").is_none());
}

#[test]
fn a_long_result_sentence_wraps_at_the_width_of_the_pane() {
    let page = mounted(Arc::new(Fake::default()));
    let sentence = "Install did not work: nothing, or only a part of it, was changed on this computer, and the rest was left as it was before";
    lock(&page.state).said = Some(sentence.to_owned());
    let width = 320.0;
    let tree = laid_out(&page, width, 500.0);
    let node = tree.query_by_id("referenced-outcome").expect("the result");
    let at = tree.get_absolute_bounds(node).expect("its bounds");
    assert!(
        at.x >= 0.0 && at.x + at.width <= width,
        "the sentence runs over the edge: {at:?}"
    );
    assert!(at.height > 30.0, "the sentence is on one line: {at:?}");
}
