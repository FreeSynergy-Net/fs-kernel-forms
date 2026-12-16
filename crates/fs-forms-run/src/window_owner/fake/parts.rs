//! The counting part of the double (`FakeWindows`): the stand-in records of one record of the module.
//!
//! Pattern: Fake (test double) – counting parts of the double, held in memory.

use crate::FormAt;
use std::sync::atomic::{AtomicUsize, Ordering};

use fs_kernel_decision::RequestAnswer;

use super::Open;
use crate::records::{Records, SideItem};
use crate::view::Coded;
use crate::window_owner::OpenedFrontend;

/// Pattern: Fake (test double) – stand-in for the records of one module that counts the calls it takes.
#[derive(Debug, Default)]
pub struct CountingRecords {
    calls: AtomicUsize,
    rereads: AtomicUsize,
}

impl CountingRecords {
    /// How often these records were read again.
    #[must_use]
    pub fn rereads(&self) -> usize {
        self.rereads.load(Ordering::SeqCst)
    }

    /// How many calls these records took.
    #[must_use]
    pub fn calls(&self) -> usize {
        self.calls.load(Ordering::SeqCst)
    }
}

impl Records for CountingRecords {
    fn side(&self) -> Vec<SideItem> {
        Vec::new()
    }

    fn invoke(
        &self,
        _: FormAt<'_>,
        _channel: &str,
        _record: Option<&str>,
        _values: &[(String, String)],
    ) -> RequestAnswer {
        self.calls.fetch_add(1, Ordering::SeqCst);
        crate::accepted()
    }

    fn reread(&self) -> Result<(), Coded> {
        self.rereads.fetch_add(1, Ordering::SeqCst);
        Ok(())
    }
}

pub(super) fn snapshot(open: &Open) -> Vec<OpenedFrontend> {
    let mut now: Vec<OpenedFrontend> = open
        .iter()
        .map(|(id, e)| OpenedFrontend {
            id: id.clone(),
            key: e.key.clone(),
            mode: e.mode,
            parent: e.parent.clone(),
            scope: e.scope.clone(),
        })
        .collect();
    now.sort_by(|a, b| a.id.cmp(&b.id));
    now
}
