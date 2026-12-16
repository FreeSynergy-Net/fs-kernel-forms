//! Whether input is being REPLAYED (`--steps`) on this thread. A replayed click is not a person: the write gate refuses every command
//! the module declares for people only (`human_only`) while it is. Per thread, because the player runs the handlers on the thread that
//! plays and another window of the process is not replayed.
//!
//! Pattern: Guard Object (the mark is set while a [`Replay`] lives and restored when it goes, also on a panic).

use std::cell::Cell;

thread_local! {
    static ON: Cell<bool> = const { Cell::new(false) };
}

/// Marks this thread as replaying until it is dropped.
pub(crate) struct Replay {
    before: bool,
}

impl Replay {
    pub(crate) fn begin() -> Self {
        Self {
            before: ON.replace(true),
        }
    }

    /// Whether this thread replays input now.
    pub(crate) fn active() -> bool {
        ON.get()
    }
}

impl Drop for Replay {
    fn drop(&mut self) {
        ON.set(self.before);
    }
}

#[cfg(test)]
mod tests {
    use super::Replay;

    #[test]
    fn the_mark_lives_as_long_as_the_guard_and_nests() {
        assert!(!Replay::active());
        {
            let _outer = Replay::begin();
            drop(Replay::begin());
            assert!(Replay::active(), "the outer one is still there");
        }
        assert!(!Replay::active());
    }
}
