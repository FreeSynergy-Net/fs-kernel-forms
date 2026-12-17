//! The detail page with the actions of the records its fields refer to drawn below it: one group per reference value, a button per
//! action, the reason beside an action that is off, and the sentence of a refused press.
//!
//! Pattern: Decorator ([`ReferencedPage`] over the mounted `detail-page`); the card actions of the component cannot say "off", so
//! the buttons stand below the page.

use std::sync::{Arc, Mutex, MutexGuard, PoisonError, Weak};

use fs_components::blinc::layout::div::{Div, div};
use fs_components::blinc::layout::text::text;
use fs_components_core::form_read::FormInput;
use fs_components_core::form_view::{BlincMounted, Mounted};
use fs_components_core::keys::Key;
use fs_components_widgets::craft::{Look, button};
use fs_components_widgets::detail_page::form_view::{FIELDS, WIDGET, heads};
use fs_components_words::{Args, Locale, TextId, Words as _};
use fs_interfaces::module::{RecordId, TargetType};

use super::{ActionState, Companions, ReferencedAction, ReferencedActions};
use confirm::{Pending, ask};
use run::{Running, press, settle};

mod answer;
mod confirm;
mod run;
use crate::after_write::AfterWrite;
use crate::draw::Ctx;
use crate::feed::Feed;
use crate::form_at::SourceId;
use crate::module_words::SayWith;
use crate::records::Records;
use crate::reference_fields::ReferenceFields;

/// `mounted` with the referred actions when it is a detail page, else as it is.
pub(crate) fn around(
    mounted: Arc<dyn BlincMounted>,
    input: &FormInput,
    ctx: &Ctx,
    (block, source): (&str, SourceId),
) -> Arc<dyn BlincMounted> {
    if crate::blocks::widget_of(block).as_deref() != Some(WIDGET) {
        return mounted;
    }
    Arc::new(ReferencedPage {
        inner: mounted,
        of: Arc::new(Window {
            port: ctx.referenced.clone(),
            records: ctx.records.clone(),
            feeds: ctx.feeds.clone(),
            say: ctx.say.clone(),
            locale: ctx.locale.clone(),
            after: ctx.after_write.clone(),
            block: block.to_owned(),
            source,
        }),
        state: Arc::new(Mutex::new(State::new(input.clone()))),
    })
}

/// What the decorator needs of the window. Not the whole [`Ctx`]: it holds the mounts, and the mounts hold this.
struct Window {
    port: Arc<dyn ReferencedActions>,
    records: Arc<dyn Records>,
    feeds: Arc<Vec<Feed>>,
    say: Arc<dyn SayWith>,
    locale: Locale,
    after: AfterWrite,
    block: String,
    source: SourceId,
}

/// The actions of one referred record, under the words of its field.
struct Group {
    heading: String,
    actions: Vec<ReferencedAction>,
}

/// What the page keeps between drawings.
struct State {
    input: FormInput,
    /// The groups asked for this content.
    asked: Option<(FormInput, Arc<Vec<Group>>)>,
    /// The action that brings other things and waits for the yes.
    pending: Option<Pending>,
    /// The press that waits for its answer.
    running: Option<Running>,
    /// How the last press ended.
    said: Option<String>,
    /// Counts the presses: a button drawn before a press does nothing after it.
    round: u64,
}

impl State {
    fn new(input: FormInput) -> Self {
        Self {
            input,
            asked: None,
            pending: None,
            running: None,
            said: None,
            round: 0,
        }
    }

    /// The record the page shows.
    fn record(&self) -> Option<String> {
        self.input.rows.first().map(|r| r.key.clone())
    }
}

fn lock(state: &Mutex<State>) -> MutexGuard<'_, State> {
    state.lock().unwrap_or_else(PoisonError::into_inner)
}

impl Window {
    /// The values of the first record of `input` that refer to a record: (words of the field, type, id), each once.
    fn referred(&self, input: &FormInput) -> Vec<(String, TargetType, RecordId)> {
        let Some(row) = input.rows.first() else {
            return Vec::new();
        };
        let targets =
            ReferenceFields::placed(&*self.records, (&self.block, self.source), &self.feeds);
        let say = |id: &str| self.say.say(id);
        let heads = heads(input, FIELDS, &say);
        let mut out: Vec<(String, TargetType, RecordId)> = Vec::new();
        for value in row.values.iter().flat_map(|(_, values)| values) {
            let (Some(to), Some(id)) = (targets.target(&value.path), RecordId::parse(value.key()))
            else {
                continue;
            };
            if out.iter().any(|(_, t, r)| t == to && *r == id) {
                continue;
            }
            let heading = heads
                .iter()
                .find(|h| h.path == value.path)
                .map_or_else(|| value.path.clone(), |h| h.shown.clone());
            out.push((heading, to.clone(), id));
        }
        out
    }
}

/// The detail page and what stands below it.
struct ReferencedPage {
    inner: Arc<dyn BlincMounted>,
    of: Arc<Window>,
    state: Arc<Mutex<State>>,
}

impl ReferencedPage {
    /// The groups of the content shown now; asked once per content (the lock is not held while the port is asked).
    fn groups(&self) -> (Arc<Vec<Group>>, u64) {
        let input = {
            let state = lock(&self.state);
            if let Some((for_input, groups)) = &state.asked
                && *for_input == state.input
            {
                return (groups.clone(), state.round);
            }
            state.input.clone()
        };
        let groups: Vec<Group> = self
            .of
            .referred(&input)
            .into_iter()
            .map(|(heading, to, id)| Group {
                heading,
                actions: self.of.port.actions(&to, &id),
            })
            .filter(|g| !g.actions.is_empty())
            .collect();
        let groups = Arc::new(groups);
        let mut state = lock(&self.state);
        state.asked = Some((input, groups.clone()));
        (groups, state.round)
    }

    fn group(&self, number: usize, group: &Group, round: u64, busy: bool) -> Div {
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
        let mut element = div()
            .flex_col()
            .items_center()
            .gap_px(8.0)
            .child(div().child(text(&group.heading)))
            .child(buttons);
        for line in off {
            element = element.child(div().child(text(line)));
        }
        element
    }
}

impl BlincMounted for ReferencedPage {
    fn build(&self, width: f32, height: f32) -> Div {
        settle(&self.of, &self.state);
        let page = self.inner.build(width, height);
        let (groups, round) = self.groups();
        let (said, running) = {
            let state = lock(&self.state);
            let running = state.running.as_ref().map(|r| r.action().to_owned());
            (state.said.clone(), running)
        };
        if groups.is_empty() && said.is_none() && running.is_none() {
            return page;
        }
        let mut below = div()
            .id("referenced-actions")
            .flex_col()
            .items_center()
            .gap_px(16.0)
            .w(width);
        for (number, group) in groups.iter().enumerate() {
            below = below.child(self.group(number, group, round, running.is_some()));
            if let Some(step) = self.confirm_step(number, round) {
                below = below.child(step);
            }
        }
        if let Some(action) = running {
            let line = self.of.about("host-referenced-running", &action);
            below = below.child(div().id("referenced-running").child(text(line)));
        }
        if let Some(sentence) = said {
            below = below.child(div().id("referenced-outcome").child(text(sentence)));
        }
        div().w(width).flex_col().child(page).child(below)
    }
}

impl Mounted for ReferencedPage {
    fn refresh(&self, input: FormInput) {
        {
            let mut state = lock(&self.state);
            let first = |i: &FormInput| i.rows.first().map(|r| r.key.clone());
            if first(&state.input) != first(&input) {
                state.said = None;
            }
            // what the person was shown may no longer be what would run
            if state.input != input && state.pending.take().is_some() {
                state.round += 1;
            }
            state.input = input.clone();
        }
        self.inner.refresh(input);
    }

    fn key(&self, key: Key) -> bool {
        self.inner.key(key)
    }
}

#[cfg(test)]
mod tests;
