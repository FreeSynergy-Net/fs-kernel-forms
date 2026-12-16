//! How a module form window ends: who is told, once. More than one observer when a second request for the same form waits for the end
//! (single instance); all hear the same outcome.
//!
//! Pattern: Observer list with a one-shot take: the first end empties it, every later end finds nobody.

use std::sync::{Arc, Mutex, PoisonError};

use crate::open_module_form::{FormOutcome, Outcome};
use crate::window_owner::WindowId;

/// The observers of one window; `None` = it has ended.
pub(super) struct Ending {
    observers: Mutex<Option<Vec<Arc<dyn FormOutcome>>>>,
}

impl Ending {
    /// A window whose request brought `first`.
    pub(super) fn new(first: Arc<dyn FormOutcome>) -> Self {
        Self {
            observers: Mutex::new(Some(vec![first])),
        }
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, Option<Vec<Arc<dyn FormOutcome>>>> {
        self.observers
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }

    /// Whether the window has ended.
    pub(super) fn ended(&self) -> bool {
        self.lock().is_none()
    }

    /// Adds a waiting observer; `false` = the window has ended already (nothing is added).
    pub(super) fn wait(&self, observer: Arc<dyn FormOutcome>) -> bool {
        self.lock().as_mut().map(|all| all.push(observer)).is_some()
    }

    /// The window never opened for the person: it ends without a word to anybody.
    pub(super) fn drop_unheard(&self) {
        drop(self.lock().take());
    }

    /// Tells everybody `outcome` for the window `id`, once; a later end finds nobody.
    pub(super) fn tell(&self, id: &WindowId, outcome: &Outcome) {
        let all = self.lock().take().unwrap_or_default();
        for observer in all {
            observer.done(id, outcome.clone());
        }
    }
}
