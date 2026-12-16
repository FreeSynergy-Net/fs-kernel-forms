//! The open module form windows of one owner, by id. Both owners hold one; it opens a session over the records of the module, hands out
//! the handle (only the id: no confirm, no submit), and closing a window that was not confirmed tells the observer `Cancelled`.
//!
//! Pattern: Registry (one session per `WindowId`, a Multiton like the table of the open frontends).

use std::collections::HashMap;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use fs_forms_layout::FrontendKey;

use super::session::ModuleFormSession;
use crate::open_module_form::{ModuleFormOpened, OpenModuleForm};
use crate::records::Records;
use crate::view::Coded;
use crate::window_owner::{OpenedFrontend, Placement, WindowId};

/// What `enter` did.
pub(crate) enum Entered {
    /// A new session: the owner shows its window.
    New(Arc<ModuleFormSession>),
    /// The form is open already: the observer of the request waits for the end of that window and a second window is NOT made.
    Waiting(Arc<ModuleFormSession>),
}

/// The open module form windows.
#[derive(Default)]
pub(crate) struct ModuleForms {
    open: Mutex<HashMap<WindowId, Arc<ModuleFormSession>>>,
}

impl ModuleForms {
    fn lock(&self) -> MutexGuard<'_, HashMap<WindowId, Arc<ModuleFormSession>>> {
        self.open.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// The session of `req`, made and entered, but not shown: `show` of the owner may still fail ([`ModuleForms::drop_failed`]).
    ///
    /// Single instance: a form that is open already makes no second window; the request waits for its end ([`Entered::Waiting`]).
    ///
    /// # Errors
    /// The refusals of [`ModuleFormSession::start`]; `host-notice-window-id-taken{id}` when the open one has ended (refused) but not left yet.
    pub(crate) fn enter(
        &self,
        records: Arc<dyn Records>,
        req: &OpenModuleForm,
    ) -> Result<Entered, Coded> {
        let id = req.window_id();
        let mut open = self.lock();
        if let Some(first) = open.get(&id) {
            // single instance: ONE window per form; the second request waits for its end and hears the same outcome
            return if first.wait_for_end(Arc::clone(&req.outcome)) {
                Ok(Entered::Waiting(Arc::clone(first)))
            } else {
                Err(Coded::new("host-notice-window-id-taken").with("id", id.as_str()))
            };
        }
        let session = ModuleFormSession::start(records, req)?;
        open.insert(id, Arc::clone(&session));
        Ok(Entered::New(session))
    }

    /// The handle of a session that was entered.
    pub(crate) fn handle(session: &ModuleFormSession) -> ModuleFormOpened {
        ModuleFormOpened::new(session.id().clone())
    }

    /// An entered session whose window could not be shown: it leaves without a word to the observer (nothing was opened).
    pub(crate) fn drop_failed(&self, id: &WindowId) {
        if let Some(s) = self.lock().remove(id) {
            s.take_unheard();
        }
    }

    pub(crate) fn get(&self, id: &WindowId) -> Option<Arc<ModuleFormSession>> {
        self.lock().get(id).cloned()
    }

    /// An answered session leaves: its window is about to go, nobody is told.
    pub(crate) fn forget(&self, id: &WindowId) {
        self.lock().remove(id);
    }

    /// Closes `id`: it leaves the table and, if it was not answered, the observer hears `Cancelled`. `false` = not open here.
    pub(crate) fn close(&self, id: &WindowId) -> bool {
        let gone = self.lock().remove(id);
        gone.is_some_and(|s| {
            s.cancel();
            true
        })
    }

    /// The person pressed Confirm in `id`: the session confirms; accepted, the window leaves the table (the owner closes the window).
    ///
    /// # Errors
    /// `host-notice-window-unknown{id}` when it is not open; else the refusal of [`ModuleFormSession::confirm`] (the window stays, it
    /// shows the code).
    pub(crate) fn confirm(&self, id: &WindowId) -> Result<(), Coded> {
        let session = self
            .get(id)
            .ok_or_else(|| Coded::new("host-notice-window-unknown").with("id", id.as_str()))?;
        session.confirm_gesture()?;
        self.lock().remove(id);
        Ok(())
    }

    /// The person confirmed the row `field` of a record form in `id`: one write; the window stays in the table whatever the answer.
    ///
    /// # Errors
    /// `host-notice-window-unknown{id}` when it is not open; else the refusal of [`ModuleFormSession::confirm_row`].
    pub(crate) fn confirm_row(&self, id: &WindowId, field: &str) -> Result<(), Coded> {
        self.get(id)
            .ok_or_else(|| Coded::new("host-notice-window-unknown").with("id", id.as_str()))?
            .confirm_row_gesture(field)
    }

    /// What is open, as data (the module is the program, the form the frontend).
    pub(crate) fn listed(&self) -> Vec<OpenedFrontend> {
        self.lock()
            .values()
            .map(|s| OpenedFrontend {
                scope: None,
                id: s.id().clone(),
                key: FrontendKey {
                    extends: s.provider().to_string(),
                    frontend: s.form().to_owned(),
                },
                mode: Placement::Window,
                parent: None,
            })
            .collect()
    }
}
