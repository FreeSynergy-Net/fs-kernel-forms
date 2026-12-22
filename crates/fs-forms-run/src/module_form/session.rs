//! One open module form window as data and behaviour without a widget: the page, the write path of its confirm and the observer that
//! is told once how the window ended. The confirm goes through the SAME gate as the dialog of a command (`create_ask`): the expectation,
//! `in_person`, the declared parameters and the coded refusal are the gate's, nothing is copied here.
//!
//! A refusal ends a confirm-only page. A page with fields stays open for another try (a refused name, a module service not up yet) and
//! the observer hears the end once: `Confirmed`, or on closing `Refused` with the last code, or `Cancelled` when nothing was refused.
//!
//! Pattern: State (open, then ended once) with an Observer (`FormOutcome`); Command (the create command of the form) carried out by the gate.

use std::sync::{Arc, Mutex, PoisonError};

use fs_components_core::ask::CommandAsk;
use fs_components_core::form_write::{FormWrite, Gesture, WriteArg, WriteRefused};
use fs_kernel_types::ProviderName;

use super::gate_of::gate_of;
use super::mode::{FormMode, served};
use super::page::ModuleFormPage;
use super::record::RecordRead;
use super::said::ModuleSaid;
use super::{MODULE_FORM_DONE, MODULE_FORM_EDIT_UNSUPPORTED};
use crate::module_words::SayWith;
use crate::open_module_form::{FormOutcome, OpenModuleForm, Outcome};
use crate::records::Records;
use crate::view::Coded;
use crate::window_owner::WindowId;
use crate::write_gate::WriteGate;

use ending::Ending;

mod ending;
mod row;
mod words;

/// One open module form window.
pub struct ModuleFormSession {
    id: WindowId,
    provider: ProviderName,
    form: String,
    gate: WriteGate,
    command: String,
    page: Mutex<ModuleFormPage>,
    /// Says the word ids of the page: the host's words, then the serving module's.
    said: ModuleSaid,
    /// `Record` mode: the record as read last; every confirm of a row reads it again.
    record: Mutex<Option<RecordRead>>,
    /// Who is told how the window ends, once.
    ending: Ending,
}

pub(super) fn coded(why: &WriteRefused) -> Coded {
    why.params
        .iter()
        .fold(Coded::new(why.code.clone()), |c, (k, v)| {
            c.with(k, v.clone())
        })
}

pub(super) fn lock<T>(m: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    m.lock().unwrap_or_else(PoisonError::into_inner)
}

impl ModuleFormSession {
    /// The session of `req` over the `records` of its module.
    ///
    /// # Errors
    /// `form-ref-invalid` (the name of the form is not one word), `host-notice-module-form-not-served`,
    /// `host-notice-module-form-no-command`.
    pub(crate) fn start(
        records: Arc<dyn Records>,
        req: &OpenModuleForm,
    ) -> Result<Arc<Self>, Coded> {
        let form = req.form.clone().checked().map_err(|c| {
            c.params
                .iter()
                .fold(Coded::new(c.code.clone()), |n, (k, v)| n.with(k, v.clone()))
        })?;
        let served = served(&*records, &form, req.record.as_deref())?;
        let said = ModuleSaid::new(records.module_words());
        let gate = gate_of(records, &served.form, served.source, &served.command);
        // the author of the form sees an ambiguity once, when the form is loaded
        for notice in &served.notices {
            crate::write::log::say(&format!("fs-forms-run: {}", notice.code));
        }
        Ok(Arc::new(Self {
            id: req.window_id(),
            provider: req.provider.clone(),
            form: served.form.clone(),
            command: served.command.clone(),
            page: Mutex::new(ModuleFormPage::of(&served)),
            said,
            record: Mutex::new(served.record),
            gate,
            ending: Ending::new(Arc::clone(&req.outcome)),
        }))
    }

    /// The id of the window.
    #[must_use]
    pub fn id(&self) -> &WindowId {
        &self.id
    }

    /// The module that serves the form.
    #[must_use]
    pub fn provider(&self) -> &ProviderName {
        &self.provider
    }

    /// The name of the form.
    #[must_use]
    pub fn form(&self) -> &str {
        &self.form
    }

    /// The page as it stands now.
    #[must_use]
    pub fn page(&self) -> ModuleFormPage {
        lock(&self.page).clone()
    }

    /// The words of the page (host first, the serving module second): the one place the title and the labels are said.
    #[must_use]
    pub fn said(&self) -> &ModuleSaid {
        &self.said
    }

    /// The person typed `value` into the editable row `name`; a row that is not editable (or not there) is not changed.
    pub fn set_value(&self, name: &str, value: &str) {
        let mut page = lock(&self.page);
        if let Some(row) = page.rows.iter_mut().find(|r| r.name == name && r.editable) {
            value.clone_into(&mut row.value);
        }
    }

    /// Whether the window has ended (confirmed, refused or cancelled).
    #[must_use]
    pub fn ended(&self) -> bool {
        self.ending.ended()
    }

    /// A second request for the same form: its observer waits and hears the SAME outcome as the first (single instance).
    /// `false` = the window has ended already (nothing is added).
    pub(crate) fn wait_for_end(&self, observer: Arc<dyn FormOutcome>) -> bool {
        self.ending.wait(observer)
    }

    /// The window never opened for the person: it ends without a word to the observer.
    pub(crate) fn take_unheard(&self) {
        self.ending.drop_unheard();
    }

    fn tell(&self, outcome: &Outcome) {
        self.ending.tell(&self.id, outcome);
    }

    /// The person confirmed: the create command goes through the gate once, with the values of the editable rows.
    ///
    /// # Errors
    /// The code the module or the door refused with (also shown in the page and told to the observer as `Refused`);
    /// `host-notice-module-form-done` when the window has ended already (nothing is sent).
    pub(crate) fn confirm_gesture(&self) -> Result<(), Coded> {
        if self.ended() {
            return Err(Coded::new(MODULE_FORM_DONE));
        }
        // a record form confirms row by row ([`ModuleFormSession::confirm_row`]); the window's own Confirm sends nothing and ends it
        if lock(&self.page).mode == FormMode::Record {
            self.cancel();
            return Ok(());
        }
        let args: Vec<WriteArg> = lock(&self.page)
            .rows
            .iter()
            .filter(|r| r.editable && !r.value.is_empty())
            .map(|r| WriteArg::text(&r.name, &r.value))
            .collect();
        self.fire(&args)
    }

    /// The person confirmed the fields of an `Edit` page with `args`: one write through the gate. What was typed comes in here and
    /// nowhere else.
    ///
    /// # Errors
    /// The refusal of the module or the door (the window stays open, another try is possible); `host-notice-module-form-done` on a
    /// window that has ended (nothing is sent).
    pub(crate) fn submit_gesture(&self, args: &[WriteArg]) -> Result<(), Coded> {
        if self.ended() {
            return Err(Coded::new(MODULE_FORM_DONE));
        }
        self.fire(args)
    }

    /// One call of the create command; its end is told to the observer once.
    fn fire(&self, args: &[WriteArg]) -> Result<(), Coded> {
        let gesture = Gesture::new("activate").answered();
        match self.gate.fire(gesture, None, args) {
            Ok(_) => {
                lock(&self.page).notice = None;
                self.tell(&Outcome::Confirmed);
                Ok(())
            }
            Err(why) => {
                let code = coded(&why);
                let mode = {
                    let mut page = lock(&self.page);
                    page.notice = Some(code.clone());
                    page.mode
                };
                if mode != FormMode::Edit {
                    self.tell(&Outcome::Refused(code.clone()));
                }
                Err(code)
            }
        }
    }

    /// Test seam, only with the cargo feature `testing` (no shipped build enables it): the same as the Confirm button. Outside of tests
    /// no code can confirm for the person; the button of the host window is the only caller ([`ModuleFormSession::confirm_gesture`]).
    ///
    /// # Errors
    /// As the button: the code the module or the door refused with, or `host-notice-module-form-done`.
    #[cfg(feature = "testing")]
    pub fn confirm(&self) -> Result<(), Coded> {
        self.confirm_gesture()
    }

    /// Test seam like [`ModuleFormSession::confirm`], for one row of a record form.
    ///
    /// # Errors
    /// As the button of the row.
    #[cfg(feature = "testing")]
    pub fn confirm_row(&self, field: &str) -> Result<(), Coded> {
        self.confirm_row_gesture(field)
    }

    /// The window was closed (by `close`, or by the person): without a confirm it is `Cancelled`, on a page with fields whose last
    /// try was refused it is `Refused` with that code; after an end nothing is told again.
    pub fn cancel(&self) {
        let refused = {
            let page = lock(&self.page);
            page.notice.clone().filter(|_| page.mode == FormMode::Edit)
        };
        self.tell(&refused.map_or(Outcome::Cancelled, Outcome::Refused));
    }

    /// The code of an owner that cannot draw this page, `None` when it can: a record form has no drawing yet; a form with fields
    /// needs the question of its create command (the gate's refusal, e.g. `locked`, is then the code).
    #[must_use]
    pub fn undrawable(&self) -> Option<Coded> {
        let unsupported =
            || Coded::new(MODULE_FORM_EDIT_UNSUPPORTED).with("form", self.form.clone());
        let mode = lock(&self.page).mode;
        match mode {
            FormMode::Confirm => None,
            FormMode::Edit => self.ask(Arc::new(|id: &str| id.to_owned())).err(),
            FormMode::Record => Some(unsupported()),
        }
    }

    /// The question of the create command, as the gate builds it for every dialog (fields, groups, choices, defaults), its word ids
    /// said by `say`.
    ///
    /// # Errors
    /// The refusal of the gate (`locked` ...); `host-notice-module-form-edit-unsupported` when the command asks nothing.
    pub(crate) fn ask(&self, say: Arc<dyn SayWith>) -> Result<CommandAsk, Coded> {
        let mut gate = gate_of(
            Arc::clone(&self.gate.records),
            &self.form,
            self.gate.source,
            &self.command,
        );
        gate.say = say;
        gate.ask_of(Gesture::new("activate"), None)
            .map_err(|why| coded(&why))?
            .ok_or_else(|| Coded::new(MODULE_FORM_EDIT_UNSUPPORTED).with("form", self.form.clone()))
    }

    /// The records of the serving module (the sources of the choices of a field).
    pub(crate) fn records(&self) -> Arc<dyn Records> {
        Arc::clone(&self.gate.records)
    }

    /// The key of the command the confirm runs.
    #[must_use]
    pub fn command(&self) -> &str {
        &self.command
    }
}
