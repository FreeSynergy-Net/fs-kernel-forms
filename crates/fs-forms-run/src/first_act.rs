//! The first window of a run: a form a MODULE serves (`me` of the person module) that the composition root (the starter) hands to the run
//! to be shown BEFORE the window of the program. This file holds the sequencing only, no widget: which step is on (`First`, then
//! `Program`), the outcome the observer heard, and the one rule "the program window always follows, also after a refusal, a close
//! or a form that could not be started".
//!
//! Only the composition root builds a [`FirstAct`]; no [`crate::Sources`] method takes or returns it (A1, pinned by `tests/open_module_form.rs`).
//!
//! Pattern: State (`Step::First`, then `Step::Program`, once) with a Decorator of the observer ([`Relay`] forwards to the one the
//! caller gave and keeps what it heard).

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, PoisonError};

use crate::module_form::ModuleFormSession;
use crate::open_module_form::{FormOutcome, OpenModuleForm, Outcome};
use crate::records::Records;
use crate::view::Coded;
use crate::window_owner::WindowId;

/// Pattern: Value Object – the first window a run shows: the records of the module and the request of its form.
pub struct FirstAct {
    records: Arc<dyn Records>,
    form: OpenModuleForm,
}

/// Which window is up.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Step {
    /// The form of the module is shown (also after `Confirmed` or `Refused`, until its window is gone).
    First,
    /// The first window is gone: the window of the program follows.
    Program,
}

/// Pattern: Decorator – tells the observer of the request AND keeps the outcome for the run.
struct Relay {
    inner: Arc<dyn FormOutcome>,
    heard: Mutex<Option<Outcome>>,
}

impl FormOutcome for Relay {
    fn done(&self, id: &WindowId, outcome: Outcome) {
        self.heard
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .replace(outcome.clone());
        self.inner.done(id, outcome);
    }
}

/// The first act as it runs: the session the window draws (none when the form could not start), and the step.
pub struct Sequence {
    session: Option<Arc<ModuleFormSession>>,
    relay: Arc<Relay>,
    gone: AtomicBool,
}

impl FirstAct {
    /// The form `form` of a module over its `records`.
    #[must_use]
    pub fn new(records: Arc<dyn Records>, form: OpenModuleForm) -> Self {
        Self { records, form }
    }

    /// Starts the form. A form the module does not serve, or one the window cannot draw (a record form), is no reason to stop: the returned
    /// [`Sequence`] is then already at [`Step::Program`] and the observer was told `Refused` with the code, once.
    #[must_use]
    pub fn begin(self) -> Sequence {
        let relay = Arc::new(Relay {
            inner: Arc::clone(&self.form.outcome),
            heard: Mutex::new(None),
        });
        let req = OpenModuleForm::new(
            self.form.provider.clone(),
            self.form.form.clone(),
            Arc::clone(&relay) as Arc<dyn FormOutcome>,
        );
        let refused = |code: Coded| {
            relay.done(&req.window_id(), Outcome::Refused(code));
            None
        };
        let session = match ModuleFormSession::start(self.records, &req) {
            Ok(session) => match session.undrawable() {
                None => Some(session),
                Some(code) => {
                    session.take_unheard();
                    refused(code)
                }
            },
            Err(code) => refused(code),
        };
        Sequence {
            gone: AtomicBool::new(session.is_none()),
            session,
            relay,
        }
    }
}

impl Sequence {
    /// The session the window of the first act draws and confirms through; `None` when the form could not start.
    #[must_use]
    pub fn session(&self) -> Option<&Arc<ModuleFormSession>> {
        self.session.as_ref()
    }

    /// The step now: `First` until the first window is gone (or never was).
    #[must_use]
    pub fn step(&self) -> Step {
        if self.gone.load(Ordering::SeqCst) {
            Step::Program
        } else {
            Step::First
        }
    }

    /// The first window is gone (the person closed it, or Confirm or Cancel quit it): a window that was not answered ends as
    /// `Cancelled`; then the program follows. Said again, it changes nothing.
    pub fn window_closed(&self) -> Step {
        if let Some(session) = &self.session {
            session.cancel();
        }
        self.gone.store(true, Ordering::SeqCst);
        Step::Program
    }

    /// What the observer heard, `None` while the form is not answered.
    #[must_use]
    pub fn heard(&self) -> Option<Outcome> {
        self.relay
            .heard
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }
}
