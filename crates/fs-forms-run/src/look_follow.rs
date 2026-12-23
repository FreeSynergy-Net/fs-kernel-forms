//! The look of a RUNNING window follows the settings: the host hands over the opened `Settings` ([`crate::Sources::look_settings`]),
//! the style and scheme settings re-style the window as they change (`StyleFollows`), `fs.shell.language` replaces the languages of [`crate::session_surroundings`] (`LanguageFollows`), and a timer asks `Settings::refresh` at the
//! pace of `fs.shell.refresh-ms` (`Pace`). Nothing is built here: the observer, the pace and the swap are the ones of fs-components.
//!
//! Pattern: Observer (`Settings::observe` with `StyleFollows`); the timer is a guard that ends with the window.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread::JoinHandle;
use std::time::Duration;

use fs_components_app::{AppWidget, follow_settings};
use fs_kernel_types::{Clock, SystemClock};
use fs_settings::{Pace, Settings};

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
        let _follows = follow_settings(app, &settings, crate::session_surroundings());
        let stop = Arc::new(AtomicBool::new(false));
        let flag = Arc::clone(&stop);
        let beat = std::thread::spawn(move || {
            let (mut pace, clock) = (Pace::default(), SystemClock);
            let began = clock.now();
            pace.window_opened();
            while !flag.load(Ordering::Relaxed) {
                let now = u64::try_from(clock.now().millis() - began.millis()).unwrap_or(0);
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
