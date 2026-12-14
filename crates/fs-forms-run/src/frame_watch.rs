//! The change watch of ONE window, asked at the start of every build of a page: a wake (the sink of a watch counts, then wakes)
//! builds the window again, and this is where the records are read again when the counter grew and the lines of the menus are
//! set again. So a bare counter bump from any thread is enough for the window to show the change.
//!
//! Pattern: Observer (the window observes the change counter of its records at every frame; the watch behind it is the shared
//! [`ChangeWatch`], one per window).

use std::sync::{Arc, Mutex, PoisonError};

use crate::after_write::AfterWrite;
use crate::changes::ChangeWatch;
use crate::records::Records;

/// The watch of a window over its records.
pub(crate) struct FrameWatch {
    records: Arc<dyn Records>,
    watch: Mutex<ChangeWatch>,
    /// What runs when the records were read again: the window sets its menus again (`Attached::refresh_menus`).
    menus: AfterWrite,
}

impl FrameWatch {
    /// A watch that has seen the counter as it is now (the window was built from these records).
    pub(crate) fn new(records: Arc<dyn Records>, menus: AfterWrite) -> Arc<Self> {
        let mut watch = ChangeWatch::new();
        watch.grew(&*records);
        Arc::new(Self {
            records,
            watch: Mutex::new(watch),
            menus,
        })
    }

    /// Called at the start of a build: reads the records again when the counter grew, then sets the menus again. A failed read
    /// leaves the old state (`Records::stale` says so) and the menus alone.
    pub(crate) fn tick(&self) {
        let read = self
            .watch
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .read_if_grew(&*self.records);
        if read == Ok(true) {
            self.menus.fire();
        }
    }
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::{AtomicUsize, Ordering};

    use super::*;
    use crate::changes::ChangeCounter;
    use crate::records::SideItem;
    use crate::view::Coded;

    struct Counting {
        counter: ChangeCounter,
        reads: AtomicUsize,
    }

    impl Records for Counting {
        fn side(&self) -> Vec<SideItem> {
            Vec::new()
        }
        fn changed(&self) -> u64 {
            self.counter.get()
        }
        fn reread(&self) -> Result<(), Coded> {
            self.reads.fetch_add(1, Ordering::SeqCst);
            Ok(())
        }
    }

    #[test]
    fn a_bare_bump_is_read_and_sets_the_menus_once_at_the_next_build() {
        let records = Arc::new(Counting {
            counter: ChangeCounter::new(),
            reads: AtomicUsize::new(0),
        });
        let menus = AfterWrite::default();
        let fired = Arc::new(AtomicUsize::new(0));
        let seen = Arc::clone(&fired);
        menus.set(move || {
            seen.fetch_add(1, Ordering::SeqCst);
        });
        let frame = FrameWatch::new(records.clone(), menus);
        frame.tick();
        assert_eq!(
            records.reads.load(Ordering::SeqCst),
            0,
            "no change, no read"
        );
        records.counter.bump();
        frame.tick();
        frame.tick();
        assert_eq!(records.reads.load(Ordering::SeqCst), 1, "read once");
        assert_eq!(fired.load(Ordering::SeqCst), 1, "menus set once");
    }
}
