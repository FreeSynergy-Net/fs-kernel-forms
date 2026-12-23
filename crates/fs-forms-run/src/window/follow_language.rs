//! The chrome of a window (title, menus, status line) is worded again when the language of the session changes.
//!
//! Pattern: Observer by polling at the build — the hook of `AppWidget::set_before_build` asks the window's [`Edit`] which language it is
//! worded in NOW (`Edit::language`: the session's once it changed); when that differs from what the chrome shows, the title, the menus
//! and the status line are made again. The hook holds no widget (it is given one), so it makes no cycle of its own.

use std::sync::{Arc, Mutex, PoisonError};

use fs_components_app::AppWidget;
use fs_components_words::Locale;

use crate::compose::HostState;
use crate::history::Edit;
use crate::words::words;
use fs_kernel_types::Clock;

/// What the title and the status line of a window are made from (besides the language).
pub(crate) struct Wording {
    /// The title the description names; empty = the host's own word.
    pub title: String,
    pub state: HostState,
    pub lacking: Vec<String>,
    /// The clock of a window of sample data, which says so in the status line.
    pub sample: Option<Arc<dyn Clock>>,
    pub down: Option<String>,
}

/// From now on `app` is worded again whenever the language of `edit` changes; `wording` is `None` for a window whose title and status
/// the host words itself (only its menus follow).
pub(crate) fn follow(app: &AppWidget, edit: Edit, wording: Option<Wording>) {
    let shown: Mutex<Locale> = Mutex::new(edit.language());
    app.set_before_build(Arc::new(move |app: &AppWidget| {
        let now = edit.language();
        {
            let mut shown = shown.lock().unwrap_or_else(PoisonError::into_inner);
            if *shown == now {
                return;
            }
            *shown = now.clone();
        }
        let texts = words(&now);
        if let Some(w) = &wording {
            if w.title.is_empty() {
                app.set_title(texts.plain("host-title"));
            }
            app.set_status(Some(crate::status::status(
                &texts,
                w.state,
                &w.lacking,
                w.sample.as_deref(),
                w.down.as_deref(),
            )));
        }
        // a failure to refresh leaves the old lines
        let _ = edit.menus_into(app);
    }));
}
