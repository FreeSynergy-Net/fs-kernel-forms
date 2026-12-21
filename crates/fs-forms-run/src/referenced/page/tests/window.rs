//! The drawn buttons in a real window, clicked as `--steps` clicks them.
//!
//! Pattern: none (tests).

use std::sync::atomic::Ordering;

use fs_components_app::replay::parse;
use fs_components_app::{AppWidget, Element, Screen, Surface};

use super::*;

struct Shown(ReferencedPage);

impl Surface for Shown {
    fn build(&self, width: f32, height: f32) -> Box<dyn Element> {
        Box::new(self.0.build(width, height))
    }
}

/// The first click on the button of an action that brings others opens the step in a real window.
#[test]
#[cfg_attr(
    windows,
    ignore = "wgpu Validation Error on windows-2022 without a GPU adapter"
)]
fn a_click_on_an_action_that_brings_others_shows_them_and_runs_nothing() {
    let fake = Fake {
        brings: true,
        ..Fake::default()
    };
    let ran = fake.ran.clone();
    let page = mounted(Arc::new(fake));
    let state = page.state.clone();
    if clicked(page) {
        assert!(lock(&state).pending.is_some(), "the step is open");
        assert_eq!(ran.load(Ordering::SeqCst), 0);
    }
}

/// The button is in a real window and a replayed click reaches the guard: it runs nothing.
#[test]
#[cfg_attr(
    windows,
    ignore = "wgpu Validation Error on windows-2022 without a GPU adapter"
)]
fn a_click_of_a_steps_run_on_the_drawn_button_runs_nothing() {
    let fake = Fake::default();
    let ran = fake.ran.clone();
    let page = mounted(Arc::new(fake));
    let state = page.state.clone();
    if clicked(page) {
        assert!(lock(&state).said.is_some(), "the click reached the button");
        assert_eq!(ran.load(Ordering::SeqCst), 0);
    }
}

/// Clicks `referenced-0-0` of the page in a window; `false` = no graphics adapter here.
fn clicked(page: ReferencedPage) -> bool {
    let widget =
        AppWidget::new("t", vec![Screen::new("p", "p", Arc::new(Shown(page)))]).expect("a window");
    let plan = parse(
        r#"{"actions":[{"type":"pointer","id":"mouse","parameters":{"pointerType":"mouse"},"actions":[
        {"type":"pointerMove","origin":{"element-6066-11e4-a52e-4f735466cecf":"referenced-0-0"},"x":0,"y":0},
        {"type":"pointerDown","button":0},{"type":"pointerUp","button":0}]}]}"#,
    )
    .expect("a plan");
    let out = std::env::temp_dir().join(format!(
        "fs-referenced-{}-{:?}.png",
        std::process::id(),
        std::thread::current().id()
    ));
    let played = crate::steps::play(&widget, &plan, (800, 500), &out, 2, 1);
    let _ = std::fs::remove_file(&out);
    match played {
        Ok(()) => true,
        Err((why, _)) if why.to_lowercase().contains("adapter") => {
            eprintln!("skipped: no graphics adapter ({why})");
            false
        }
        Err((why, code)) => panic!("{why} ({code})"),
    }
}

/// A port that offers the install only (a package that is not on the system) gives one group with one enabled action; the page keeps
/// it, whatever else it says (the module's "absent" answer is not dropped on this side).
struct InstallOnly;

impl ReferencedActions for InstallOnly {
    fn actions(&self, _of: &TargetType, _record: &RecordId) -> Vec<ReferencedAction> {
        vec![ReferencedAction::enabled(
            line("Install"),
            Arc::new(|_: &Companions| crate::accepted()),
        )]
    }
}

#[test]
fn an_install_only_answer_is_a_group_with_the_install_button() {
    let page = mounted(Arc::new(InstallOnly));
    let (groups, _) = page.groups();
    assert_eq!(groups.len(), 1);
    assert_eq!(groups[0].actions.len(), 1);
    assert!(matches!(
        groups[0].actions[0].state(),
        ActionState::Enabled(_)
    ));
}
