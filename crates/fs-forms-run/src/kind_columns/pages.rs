//! The pages of the source the dialogs read their columns and current values from: one `wire_page` per source and scope, kept for a
//! few seconds (a page the module does not give too), so a dialog or a drawing reads the module once. Every write through the
//! decorator forgets them.
//!
//! Pattern: Cache (time-boxed, cleared by writes) over the port `Records::wire_page`.

use crate::WireRow;
use fs_kernel_types::Utc;
use std::collections::HashMap;
use std::sync::{Arc, Mutex, PoisonError};

/// How many seconds an answer may be used again.
const KEEP: i64 = 3;

type Page = Option<Arc<Vec<WireRow>>>;

/// The answers read lately, by source number and scope.
#[derive(Default)]
pub(super) struct Pages(Mutex<HashMap<(u32, String), (Utc, Page)>>);

impl Pages {
    /// The page of `scope` of source `n`: kept, or read by `read` now (`None` = the module gives none).
    pub(super) fn of(
        &self,
        (n, scope): (u32, &str),
        now: Utc,
        read: impl FnOnce() -> Option<Vec<WireRow>>,
    ) -> Page {
        let key = (n, scope.to_owned());
        if let Some((_, page)) = self
            .0
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .get(&key)
            .filter(|(at, _)| (now.millis() - at.millis()) < KEEP * 1000)
        {
            return page.clone();
        }
        // the module is asked without the lock: it may be slow
        let page = read().map(Arc::new);
        self.0
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .insert(key, (now, page.clone()));
        page
    }

    /// A write happened: nothing kept is true any more.
    pub(super) fn forget(&self) {
        self.0
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clear();
    }
}
