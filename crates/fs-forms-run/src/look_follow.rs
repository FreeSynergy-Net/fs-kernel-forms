//! The look of a RUNNING window follows the settings: the host hands over the opened `Settings` ([`crate::Sources::look_settings`]),
//! the style and scheme settings re-style the window as they change (`StyleFollows`), and a timer asks `Settings::refresh` at the
//! pace of `fs.shell.refresh-ms` (`Pace`). Nothing is built here: the observer, the pace and the swap are the ones of fs-components.
//!
//! Pattern: Observer (`Settings::observe` with `StyleFollows`); the timer is a guard that ends with the window.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread::JoinHandle;
use std::time::Duration;

use crate::clock::{Clock, SystemClock};
use fs_components_app::{AppWidget, follow_settings};
use fs_components_render::SessionSurroundings;
use fs_settings::{Pace, Settings};
use fs_types::variants::LanguageChain;

/// The timer that asks the settings for changes while the window is open; it ends when this is dropped.
pub struct LookFollow {
    stop: Arc<AtomicBool>,
    beat: Option<JoinHandle<()>>,
}

impl LookFollow {
    /// The follower of a window the host runs, or none: a picture run (`real` false) or a host without look settings follows nothing.
    #[must_use]
    pub fn of_window(real: bool, sources: &dyn crate::Sources, app: &AppWidget) -> Option<Self> {
        real.then(|| sources.look_settings())
            .flatten()
            .map(|settings| Self::start(app, settings))
    }

    /// The window of `app` follows `settings` from now on (call it before the window opens).
    #[must_use]
    pub fn start(app: &AppWidget, settings: Arc<Settings>) -> Self {
        // A program with no session language of its own passes an empty chain (components 0.15.0); `follow_settings` also follows `fs.shell.language`.
        let around = SessionSurroundings::new(LanguageChain::new(Vec::new()));
        let _follows = follow_settings(app, &settings, &around);
        let stop = Arc::new(AtomicBool::new(false));
        let flag = Arc::clone(&stop);
        let beat = std::thread::spawn(move || {
            let (mut pace, clock) = (Pace::default(), SystemClock);
            let began = clock.now();
            pace.window_opened();
            while !flag.load(Ordering::Relaxed) {
                let now = u64::try_from((clock.now() - began).num_milliseconds()).unwrap_or(0);
                pace.tick(now, &settings);
                std::thread::sleep(Duration::from_millis(Pace::MIN_MS));
            }
        });
        Self {
            stop,
            beat: Some(beat),
        }
    }
}

impl Drop for LookFollow {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        if let Some(beat) = self.beat.take() {
            let _ = beat.join();
        }
    }
}
