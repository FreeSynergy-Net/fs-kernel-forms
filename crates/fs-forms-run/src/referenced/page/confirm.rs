//! The step between a press and an action that brings other things: the names of everything that comes with it, a yes and a no.
//!
//! Pattern: State (an action waits in [`Pending`] until the yes or the no).

use std::sync::{Arc, Mutex, Weak};

use fs_components::blinc::layout::div::{Div, div};
use fs_components::blinc::layout::text::text;
use fs_components_widgets::craft::{Look, button};

use super::{ReferencedPage, State, lock, press};
use crate::referenced::{Companions, InvokeAction, ReferencedAction};
use crate::repaint::{BlincRepaint, Repaint as _};

/// What waits for the yes: exactly what was shown is what runs.
#[derive(Clone)]
pub(super) struct Pending {
    group: usize,
    pub(super) with: Companions,
    pub(super) invoke: Arc<dyn InvokeAction>,
    action: ReferencedAction,
}

/// The first press: nothing runs, the step is opened.
pub(super) fn ask(
    state: &Mutex<State>,
    round: u64,
    group: usize,
    with: &Companions,
    invoke: &Arc<dyn InvokeAction>,
    action: &ReferencedAction,
) {
    {
        let mut state = lock(state);
        if state.round != round {
            return;
        }
        state.round += 1;
        state.said = None;
        state.pending = Some(Pending {
            group,
            with: with.clone(),
            invoke: invoke.clone(),
            action: action.clone(),
        });
    }
    BlincRepaint.wake();
}

/// The no: nothing runs.
pub(super) fn dismiss(state: &Mutex<State>, round: u64) {
    {
        let mut state = lock(state);
        if state.round != round {
            return;
        }
        state.round += 1;
        state.pending = None;
    }
    BlincRepaint.wake();
}

impl ReferencedPage {
    /// The step of the group `number`, when an action of it waits.
    pub(super) fn confirm_step(&self, number: usize, round: u64) -> Option<Div> {
        let pending = lock(&self.state).pending.clone()?;
        if pending.group != number {
            return None;
        }
        let words = self.of.read(pending.action.label());
        let texts = self.of.texts();
        let head = self.of.head(&words, &pending.with);
        let mut step = div()
            .id("referenced-confirm-step")
            .flex_col()
            .items_center()
            .gap_px(4.0)
            .child(div().child(text(head)));
        for one in pending.with.all() {
            step = step.child(div().child(text(self.of.read(one.shown()))));
        }
        let weak = || -> Weak<Mutex<State>> { Arc::downgrade(&self.state) };
        let (of, state, invoke) = (self.of.clone(), weak(), pending.invoke.clone());
        // the yes hands over exactly the set drawn here
        let shown = pending.with.clone();
        let said = words.clone();
        let yes = move || {
            if let Some(state) = state.upgrade() {
                press(
                    &of,
                    &state,
                    round,
                    said.clone(),
                    (invoke.clone(), shown.clone()),
                );
            }
        };
        let state = weak();
        let no = move || {
            if let Some(state) = state.upgrade() {
                dismiss(&state, round);
            }
        };
        let cancel = texts.plain("module-form-cancel");
        Some(
            step.child(
                div()
                    .flex_row()
                    .gap_px(8.0)
                    .child(button(
                        "referenced-yes",
                        &words,
                        Look::Fill,
                        true,
                        Arc::new(yes),
                    ))
                    .child(button(
                        "referenced-no",
                        &cancel,
                        Look::Line,
                        true,
                        Arc::new(no),
                    )),
            ),
        )
    }
}
