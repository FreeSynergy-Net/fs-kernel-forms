//! One press: the command runs on a thread of its own (an install may take minutes), the page says that it runs and takes the
//! answer at its next build, on the window's thread.
//!
//! Pattern: State (a page is idle or [`Running`]) with Command ([`InvokeAction`]) behind a guard (the press).

use std::sync::{Arc, Mutex, PoisonError};
use std::thread;

use fs_kernel_decision::RequestAnswer;

use super::{State, Window, lock};
use crate::referenced::{Companions, InvokeAction};
use crate::repaint::{BlincRepaint, Repaint as _};
use crate::replaying::Replay;

/// Where the thread of a press puts the answer.
type Slot = Arc<Mutex<Option<RequestAnswer>>>;

/// The press that has not been answered yet.
#[derive(Clone)]
pub(super) struct Running {
    /// The record the page showed at the press.
    record: Option<String>,
    /// The words of the action.
    action: String,
    answer: Slot,
}

impl Running {
    /// The words of the action that runs.
    pub(super) fn action(&self) -> &str {
        &self.action
    }

    /// Whether the answer is there.
    #[cfg(test)]
    pub(super) fn answered(&self) -> bool {
        self.answer
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .is_some()
    }
}

/// Puts the answer in the slot and wakes the window; a command that dies without one is unfinished: what it did is not known.
struct Delivery {
    slot: Slot,
    answer: Option<RequestAnswer>,
}

impl Drop for Delivery {
    fn drop(&mut self) {
        let answer = self
            .answer
            .take()
            .unwrap_or_else(|| crate::refused("host-job-unfinished"));
        *self.slot.lock().unwrap_or_else(PoisonError::into_inner) = Some(answer);
        BlincRepaint.wake();
    }
}

/// One press of the button drawn in `round`; `action` are its words.
pub(super) fn press(
    of: &Window,
    state: &Mutex<State>,
    round: u64,
    action: String,
    (invoke, shown): (Arc<dyn InvokeAction>, Companions),
) {
    let slot = Slot::default();
    {
        let mut state = lock(state);
        if state.round != round || state.running.is_some() {
            return;
        }
        // a replayed click is not a person; asked here, the mark is per thread
        if Replay::active() {
            state.said = Some(of.texts().plain("host-reason-human-only"));
            return;
        }
        state.round += 1;
        state.pending = None;
        state.said = None;
        state.running = Some(Running {
            record: state.record(),
            action,
            answer: slot.clone(),
        });
    }
    let delivery = Delivery { slot, answer: None };
    thread::spawn(move || {
        // the whole guard moves in: it delivers when the thread ends, however it ends
        let mut delivery = delivery;
        delivery.answer = Some(invoke.invoke(&shown));
    });
    BlincRepaint.wake();
}

/// Takes the answer of the press when it is there: says how it ended and reads the records and actions again.
pub(super) fn settle(of: &Window, state: &Mutex<State>) {
    let (answer, running) = {
        let mut state = lock(state);
        let Some(running) = state.running.clone() else {
            return;
        };
        let taken = running
            .answer
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .take();
        let Some(answer) = taken else {
            return;
        };
        state.running = None;
        state.asked = None;
        state.round += 1;
        (answer, running)
    };
    let said = of
        .sentence(&answer)
        .unwrap_or_else(|| of.about("host-referenced-done", &running.action));
    {
        let mut state = lock(state);
        // the answer belongs to the record that was shown at the press
        if state.record() == running.record {
            state.said = Some(said);
        }
    }
    // a refused command may have changed something too; a failed read is the stale notice of the records
    let _ = of.records.reread();
    of.after.fire();
}
