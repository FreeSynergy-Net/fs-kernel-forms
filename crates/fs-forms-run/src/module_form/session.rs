//! One open module form window as data and behaviour without a widget: the page, the write path of its confirm and the observer that
//! is told once how the window ended. The confirm goes through the SAME gate as the dialog of a command (`create_ask`): the expectation,
//! `in_person`, the declared parameters and the coded refusal are the gate's, nothing is copied here.
//!
//! Pattern: State (open, then ended once) with an Observer (`FormOutcome`); Command (the create command of the form) carried out by the gate.

use std::sync::{Arc, Mutex, PoisonError};

use fs_components_core::form_write::{FormWrite, Gesture, WriteArg, WriteRefused};
use fs_components_mf2::Mf2Texts;
use fs_components_words::{Locale, TextId};
use fs_types::ProviderName;

use super::gate_of::gate_of;
use super::mode::{FormMode, served};
use super::page::ModuleFormPage;
use super::record::RecordRead;
use super::said::ModuleSaid;
use super::{MODULE_FORM_DONE, MODULE_FORM_EDIT_UNSUPPORTED, MODULE_FORM_ROW_READ_ONLY};
use crate::open_module_form::{FormOutcome, OpenModuleForm, Outcome};
use crate::records::Records;
use crate::view::Coded;
use crate::window_owner::WindowId;
use crate::write_gate::WriteGate;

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
    /// Taken at the end: the window ends once. More than one when a second request for the same form waits for the end (single
    /// instance); all hear the same outcome.
    observers: Mutex<Option<Vec<Arc<dyn FormOutcome>>>>,
}

fn coded(why: &WriteRefused) -> Coded {
    why.params
        .iter()
        .fold(Coded::new(why.code.clone()), |c, (k, v)| {
            c.with(k, v.clone())
        })
}

fn lock<T>(m: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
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
            observers: Mutex::new(Some(vec![Arc::clone(&req.outcome)])),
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

    /// The title of the window: the text of the module for its create command, else the shared "Set up"; never the raw id.
    #[must_use]
    pub fn title_text(&self, texts: &Mf2Texts, locale: &Locale) -> String {
        self.said
            .title(texts, locale, &TextId::new(lock(&self.page).title.as_str()))
    }

    /// The explaining sentence of the form, `None` when the module brings none (nothing is shown then).
    #[must_use]
    pub fn explaining_text(&self, texts: &Mf2Texts, locale: &Locale) -> Option<String> {
        self.said
            .explaining(texts, locale, &TextId::new(lock(&self.page).title.as_str()))
    }

    /// The lines of the page body: each row as `label: value`, then the refusal of the last confirm as its sentence.
    #[must_use]
    pub fn lines(&self, texts: &Mf2Texts, locale: &Locale) -> Vec<String> {
        let page = self.page();
        page.rows
            .iter()
            .map(|r| {
                format!(
                    "{}: {}",
                    self.said
                        .say_or_id(texts, locale, &TextId::new(r.label.as_str())),
                    r.value
                )
            })
            .chain(page.notice.iter().map(|c| texts.plain(&c.code)))
            .collect()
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
        lock(&self.observers).is_none()
    }

    /// A second request for the same form: its observer waits and hears the SAME outcome as the first (single instance).
    /// `false` = the window has ended already (nothing is added).
    pub(crate) fn wait_for_end(&self, observer: Arc<dyn FormOutcome>) -> bool {
        lock(&self.observers)
            .as_mut()
            .map(|all| all.push(observer))
            .is_some()
    }

    /// The observers, taken once: whoever gets them tells the outcome; every later end finds none.
    fn take_observers(&self) -> Vec<Arc<dyn FormOutcome>> {
        lock(&self.observers).take().unwrap_or_default()
    }

    /// The window never opened for the person: it ends without a word to the observer.
    pub(crate) fn take_unheard(&self) {
        drop(self.take_observers());
    }

    fn tell(&self, outcome: &Outcome) {
        for observer in self.take_observers() {
            observer.done(&self.id, outcome.clone());
        }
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
        let gesture = Gesture::new("activate").answered();
        match self.gate.fire(gesture, None, &args) {
            Ok(_) => {
                self.tell(&Outcome::Confirmed);
                Ok(())
            }
            Err(why) => {
                let code = coded(&why);
                lock(&self.page).notice = Some(code.clone());
                self.tell(&Outcome::Refused(code.clone()));
                Err(code)
            }
        }
    }

    /// The person confirmed the row `field` of a record form: ONE write of its command through the same gate as `confirm` (the page's record
    /// revision is the expectation, `in_person` and the refusal are the gate's), then the record is read again. The window stays open;
    /// a refusal shows on THAT row (and is returned).
    ///
    /// # Errors
    /// `host-notice-module-form-done` when the window has ended; `host-notice-module-form-row-read-only{form, field}` for a row that
    /// is not editable (nothing is sent); else the code the module or the door refused with.
    pub(crate) fn confirm_row_gesture(&self, field: &str) -> Result<(), Coded> {
        if self.ended() {
            return Err(Coded::new(MODULE_FORM_DONE));
        }
        let read_only = || {
            Coded::new(MODULE_FORM_ROW_READ_ONLY)
                .with("form", self.form.clone())
                .with("field", field.to_owned())
        };
        let (command, value) = lock(&self.page)
            .rows
            .iter()
            .find(|r| r.name == field)
            .and_then(|r| r.command.clone().map(|c| (c, r.value.clone())))
            .ok_or_else(read_only)?;
        let record = lock(&self.record).clone().ok_or_else(read_only)?;
        let gate = gate_of(
            Arc::clone(&self.gate.records),
            &self.form,
            record.source,
            &command,
        );
        let done = gate.fire(
            Gesture::new("activate").answered(),
            Some(&record.id),
            &[WriteArg::text(field, &value)],
        );
        let refusal = done.err().map(|why| coded(&why));
        self.show_again(&record, field, refusal.as_ref(), &value);
        refusal.map_or(Ok(()), Err)
    }

    /// The page after a confirm of the row `field`: the record read again; `refusal` is shown on that row, which keeps what was typed
    /// unless the record changed under it (then the typed text belongs to the old record).
    fn show_again(&self, was: &RecordRead, field: &str, refusal: Option<&Coded>, typed: &str) {
        match was.again(&*self.gate.records) {
            Ok(fresh) => {
                let mut rows = fresh.rows();
                if let Some(row) = rows.iter_mut().find(|r| r.name == field) {
                    row.refusal = refusal.cloned();
                    if refusal.is_some_and(|c| !crate::write::conflict::is_conflict(c))
                        && row.editable
                    {
                        typed.clone_into(&mut row.value);
                    }
                }
                let mut page = lock(&self.page);
                page.rows = rows;
                page.revision.clone_from(&fresh.revision);
                page.notice = None;
                drop(page);
                *lock(&self.record) = Some(fresh);
            }
            Err(code) => lock(&self.page).notice = Some(code),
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

    /// The window was closed (by `close`, or by the person): without a confirm it is `Cancelled`; after one nothing is told again.
    pub fn cancel(&self) {
        self.tell(&Outcome::Cancelled);
    }

    /// The code of an owner that cannot draw this page yet, `None` when it can: the fields of `Edit` need input widgets.
    #[must_use]
    pub fn undrawable(&self) -> Option<Coded> {
        (lock(&self.page).mode != FormMode::Confirm)
            .then(|| Coded::new(MODULE_FORM_EDIT_UNSUPPORTED).with("form", self.form.clone()))
    }

    /// The key of the command the confirm runs.
    #[must_use]
    pub fn command(&self) -> &str {
        &self.command
    }
}
