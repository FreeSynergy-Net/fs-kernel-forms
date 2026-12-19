//! The pages of the source the dialogs read their columns and current values from: one `wire_page` per scope, kept for a few seconds
//! so a dialog (many parameters, each asking a value) reads the module once. Every write through the decorator forgets them.
//!
//! Pattern: Cache (time-boxed, cleared by writes) over the port `Records::wire_page`.

use std::collections::HashMap;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use crate::WireRow;

/// How long a page may be used again.
const KEEP: Duration = Duration::from_secs(3);

type Page = Arc<Vec<WireRow>>;

/// The pages read lately, by scope.
#[derive(Default)]
pub(super) struct Pages(Mutex<HashMap<String, (Instant, Page)>>);

impl Pages {
    /// The page of `scope`: kept, or read by `read` now (`None` = the module gives none).
    pub(super) fn of(
        &self,
        scope: &str,
        read: impl FnOnce() -> Option<Vec<WireRow>>,
    ) -> Option<Page> {
        let mut held = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some((at, page)) = held.get(scope).filter(|(at, _)| at.elapsed() < KEEP) {
            let _ = at;
            return Some(page.clone());
        }
        let page = Arc::new(read()?);
        held.insert(scope.to_owned(), (Instant::now(), page.clone()));
        Some(page)
    }

    /// A write happened: nothing kept is true any more.
    pub(super) fn forget(&self) {
        self.0
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clear();
    }
}
