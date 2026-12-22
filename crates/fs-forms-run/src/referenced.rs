//! The actions of a record a field REFERS to (`FieldDescription{basic: Reference, target}`): forms owns the PORT, the host implements
//! it (it knows which module owns the type, asks that module's door on the person's own seat and adds its own "Open"), forms only
//! draws what it gets and calls `invoke` on a press. There is no description syntax for this and no seat, person or identity in any
//! signature here: forms cannot pick or change a seat.
//!
//! Pattern: Port ([`ReferencedActions`]) with Command objects ([`InvokeAction`]) and a Null Object ([`NoReferencedActions`]); the
//! drawing is a Decorator over the detail page (`page`).
//!
//! SECURITY: an action that brings other things ([`Companions`]) shows their names first and runs only on the yes of that step.
//! `invoke` is called from a press on a drawn button only, and never while input is replayed (`--steps`), whatever the
//! command is (stricter than the write gate, which refuses the `human_only` ones; forms is not told which these are).

use std::fmt;
use std::sync::Arc;

use fs_components_words::Readable;
use fs_kernel_decision::RequestAnswer;
use fs_kernel_interfaces::module::{RecordId, TargetType};

#[cfg(test)]
mod fixture;
mod page;

#[cfg(test)]
pub(crate) use fixture::offer_records;

pub(crate) use page::around;

/// Pattern: Command - what a press on an enabled action does. A closure is one.
pub trait InvokeAction: Send + Sync {
    /// Run it on the person's own seat. Called on a thread of its own, so it blocks until the work has ENDED (an install: installed,
    /// denied or failed) and must not need the window's thread; the page says meanwhile that it runs. `shown` is exactly what the person was shown before the yes (empty when the action brings
    /// nothing): the command carries it, so the owner can refuse a set that changed. A refusal is shown in the window as a sentence.
    fn invoke(&self, shown: &Companions) -> RequestAnswer;
}

impl<F: Fn(&Companions) -> RequestAnswer + Send + Sync> InvokeAction for F {
    fn invoke(&self, shown: &Companions) -> RequestAnswer {
        self(shown)
    }
}

/// Whether an action can be pressed now.
#[derive(Clone)]
pub enum ActionState {
    /// A press runs the command.
    Enabled(Arc<dyn InvokeAction>),
    /// Drawn off, with the reason beside it; nothing can be run.
    Disabled(Arc<dyn Readable>),
}

/// Pattern: Value Object - one thing that comes with an action: which record it is and the words a person reads for it.
#[derive(Clone)]
pub struct Companion {
    record: RecordId,
    shown: Arc<dyn Readable>,
}

impl Companion {
    /// The record (a package) and its name as a person reads it.
    #[must_use]
    pub fn new(record: RecordId, shown: Arc<dyn Readable>) -> Self {
        Self { record, shown }
    }

    /// Which record it is (what the command sends back).
    #[must_use]
    pub fn record(&self) -> &RecordId {
        &self.record
    }

    /// The words of it.
    #[must_use]
    pub fn shown(&self) -> &dyn Readable {
        &*self.shown
    }
}

/// Pattern: Value Object - what comes with an action besides the referred record: everything a person reads before it runs (every
/// package an install brings).
#[derive(Clone, Default)]
pub struct Companions(Vec<Companion>);

impl Companions {
    /// The companions, in the order they are shown.
    #[must_use]
    pub fn new(all: impl IntoIterator<Item = Companion>) -> Self {
        Self(all.into_iter().collect())
    }

    /// Each of them.
    #[must_use]
    pub fn all(&self) -> &[Companion] {
        &self.0
    }
}

/// One action on a referred record: its words, whether it can be pressed and what comes with it.
#[derive(Clone)]
pub struct ReferencedAction {
    label: Arc<dyn Readable>,
    state: ActionState,
    brings: Option<Companions>,
}

impl ReferencedAction {
    /// An action that can be pressed.
    #[must_use]
    pub fn enabled(label: Arc<dyn Readable>, invoke: Arc<dyn InvokeAction>) -> Self {
        Self {
            label,
            state: ActionState::Enabled(invoke),
            brings: None,
        }
    }

    /// An action that cannot be pressed, and why.
    #[must_use]
    pub fn disabled(label: Arc<dyn Readable>, why: Arc<dyn Readable>) -> Self {
        Self {
            label,
            state: ActionState::Disabled(why),
            brings: None,
        }
    }

    /// The same action with what comes with it: a press then runs nothing, it shows the names and asks; only the yes invokes.
    #[must_use]
    pub fn bringing(mut self, with: Companions) -> Self {
        self.brings = Some(with);
        self
    }

    /// What comes with the action, if it says so.
    #[must_use]
    pub fn brings(&self) -> Option<&Companions> {
        self.brings.as_ref()
    }

    /// The words of the action.
    #[must_use]
    pub fn label(&self) -> &dyn Readable {
        &*self.label
    }

    /// Whether it can be pressed.
    #[must_use]
    pub fn state(&self) -> &ActionState {
        &self.state
    }
}

impl fmt::Debug for ReferencedAction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ReferencedAction")
            .field("label", &self.label.id())
            .field("enabled", &matches!(self.state, ActionState::Enabled(_)))
            .field("brings", &self.brings.as_ref().map(|w| w.0.len()))
            .finish()
    }
}

/// Pattern: Port - what a person may do with a record of another type that a field of the shown record refers to.
pub trait ReferencedActions: Send + Sync {
    /// The actions on `record` of the type `of`, in the order they are drawn. Asked while a detail page is drawn, once per content of
    /// the page (again after a press): a read, it must change nothing. Default: none.
    fn actions(&self, _of: &TargetType, _record: &RecordId) -> Vec<ReferencedAction> {
        Vec::new()
    }
}

/// The Null Object: a host that offers no action on referred records; nothing is drawn.
#[derive(Clone, Copy, Debug, Default)]
pub struct NoReferencedActions;

impl ReferencedActions for NoReferencedActions {}
