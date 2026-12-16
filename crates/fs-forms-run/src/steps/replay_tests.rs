//! `steps::play` marks its thread as replaying while the plan plays, and only then (the write gate reads the mark).
//!
//! Pattern: none (tests).

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use fs_components::blinc::layout::div::div;
use fs_components_app::replay::parse;
use fs_components_app::{AppWidget, Element, Screen, Surface};

use crate::replaying::Replay;

/// Keeps whether its thread was replaying at the last drawing.
struct Looks(Arc<AtomicBool>);

impl Surface for Looks {
    fn build(&self, _: f32, _: f32) -> Box<dyn Element> {
        self.0.store(Replay::active(), Ordering::SeqCst);
        Box::new(div())
    }
}

#[test]
#[cfg_attr(
    windows,
    ignore = "wgpu Validation Error on windows-2022 without a GPU adapter"
)]
fn the_player_replays_while_it_plays() {
    let seen = Arc::new(AtomicBool::new(false));
    let screen = Screen::new("looks", "looks", Arc::new(Looks(Arc::clone(&seen))));
    let widget = AppWidget::new("looks", vec![screen]).unwrap();
    let plan = parse(r#"{"actions":[]}"#).unwrap();
    let dir = tempfile::tempdir().unwrap();
    let played = super::play(&widget, &plan, (200, 100), &dir.path().join("p.png"), 2, 1);
    match played {
        Ok(()) => assert!(seen.load(Ordering::SeqCst), "drawn while replaying"),
        Err((message, _)) if message.to_lowercase().contains("adapter") => {
            eprintln!("skipped: no graphics adapter ({message})");
        }
        Err((message, code)) => panic!("{message} ({code})"),
    }
    assert!(!Replay::active(), "over after the plan");
}
