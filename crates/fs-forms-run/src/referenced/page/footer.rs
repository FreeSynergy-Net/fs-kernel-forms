//! The footer of the detail page: the buttons of the record itself, one per line of its menu, and why a locked line is off.
//!
//! Pattern: Adapter (the menu lines of the write port in, buttons out); a press goes the one way every menu line goes.

use std::sync::Arc;

use fs_components::blinc::layout::div::{Div, div};
use fs_components_core::menu::MenuLine;
use fs_components_widgets::craft::{Look, button};
use fs_components_words::{Args, TextId, Words as _};

use super::{ActionState, Companions, Group, ReferencedPage, State, lock};
use super::{confirm::ask, run::press};
use fs_components::blinc::layout::text::text;
use std::sync::{Mutex, Weak};

/// The space between the blocks of the footer, in pixels.
pub(super) const GAP: f32 = 16.0;
/// The padding of the footer, in pixels.
pub(super) const PAD: f32 = 12.0;

/// One sentence of the footer: it takes the width the footer has inside its padding and WRAPS there, so a long sentence (a refusal, a
/// result) is read to its end and never cut at the edge of the pane.
pub(super) fn wrapped(id: Option<&str>, line: String, width: f32) -> Div {
    let inner = (width - 2.0 * PAD).max(0.0);
    let line = div().w(inner).child(text(line));
    match id {
        Some(id) => line.id(id),
        None => line,
    }
}

impl ReferencedPage {
    /// The lines of the menu of the shown record: every command the description binds to it, a locked one with its reason.
    pub(super) fn lines(&self) -> (String, Vec<MenuLine>) {
        let Some(key) = lock(&self.state).record() else {
            return (String::new(), Vec::new());
        };
        let lines = self.of.made.write.menu_lines(Some(&key));
        (key, lines)
    }

    /// The row of the buttons of the record itself: one per line, pressed the way a menu line is chosen.
    pub(super) fn own_row(&self, key: &str, lines: &[MenuLine], busy: bool) -> Div {
        let mut row = div().id("detail-actions").flex_row().gap_px(8.0);
        for (n, line) in lines.iter().enumerate() {
            let id = format!("detail-action-{n}");
            let words = line.shown_label();
            let act = {
                let (run, key, entry) = (self.of.run.clone(), key.to_owned(), line.entry.clone());
                move || run.run_entry(&key, "detail-page", &entry)
            };
            row = row.child(button(
                &id,
                &words,
                Look::Line,
                !busy && line.locked.is_none(),
                Arc::new(act),
            ));
        }
        row
    }

    /// Why a locked line is off, in a sentence (empty for a line that is not locked).
    pub(super) fn off_lines(&self, lines: &[MenuLine]) -> Vec<String> {
        let say = |id: &str| (self.of.made.say)(id);
        lines
            .iter()
            .filter_map(|l| {
                let why = l.reason(&say)?;
                let args = Args::new()
                    .text("action", l.label.as_str())
                    .text("why", why.as_str());
                let line = self
                    .of
                    .texts()
                    .say(&TextId::new("host-referenced-off"), &args);
                Some(line.text().to_owned())
            })
            .collect()
    }

    pub(super) fn group(&self, number: usize, group: &Group, round: u64, busy: bool) -> Div {
        let mut buttons = div().flex_row().gap_px(8.0);
        let mut off = Vec::new();
        for (n, action) in group.actions.iter().enumerate() {
            let words = self.of.read(action.label());
            let id = format!("referenced-{number}-{n}");
            let drawn = match action.state() {
                ActionState::Enabled(invoke) => {
                    // weak: a button must not keep the page's module connection alive after the window is gone
                    let (of, state): (_, Weak<Mutex<State>>) =
                        (self.of.clone(), Arc::downgrade(&self.state));
                    let (invoke, action) = (invoke.clone(), action.clone());
                    let act = move || {
                        let Some(state) = state.upgrade() else {
                            return;
                        };
                        // what brings other things asks first; the yes of that step invokes
                        match action.brings() {
                            Some(with) => ask(&state, round, number, with, &invoke, &action),
                            None => press(
                                &of,
                                &state,
                                round,
                                of.read(action.label()),
                                (invoke.clone(), Companions::default()),
                            ),
                        }
                    };
                    button(&id, &words, Look::Line, !busy, Arc::new(act))
                }
                ActionState::Disabled(why) => {
                    let why = self.of.read(&**why);
                    let args = Args::new()
                        .text("action", words.as_str())
                        .text("why", why.as_str());
                    let line = self
                        .of
                        .texts()
                        .say(&TextId::new("host-referenced-off"), &args);
                    off.push(line.text().to_owned());
                    button(&id, &words, Look::Line, false, Arc::new(|| {}))
                }
            };
            buttons = buttons.child(drawn);
        }
        // while the step of this group waits for its yes, the step stands in the place of the buttons (one consent, not two rows)
        let waiting = lock(&self.state)
            .pending
            .as_ref()
            .is_some_and(|p| p.group_is(number));
        let mut element = div()
            .flex_col()
            .items_center()
            .gap_px(8.0)
            .child(div().child(text(&group.heading)));
        if !waiting {
            element = element.child(buttons);
        }
        for line in off {
            element = element.child(div().child(text(line)));
        }
        element
    }
}
