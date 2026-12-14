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

use super::mode::{FormMode, served};
use super::page::ModuleFormPage;
use super::said::ModuleSaid;
use super::{MODULE_FORM_DONE, MODULE_FORM_EDIT_UNSUPPORTED};
use crate::after_write::AfterWrite;
use crate::open_module_form::{FormOutcome, OpenModuleForm, Outcome};
use crate::records::Records;
use crate::view::{ActionView, Coded};
use crate::window_owner::WindowId;
use crate::write_gate::WriteGate;

/// The place of the page in the gate (the one action of the page is bound here).
const PLACE: &str = "module-form";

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
    /// Taken at the end: the window ends once.
    observer: Mutex<Option<Arc<dyn FormOutcome>>>,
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
        let served = served(&*records, &form)?;
        let said = ModuleSaid::new(records.module_words());
        let action = ActionView {
            trigger: "activate".to_owned(),
            source: served.source,
            at: Some(PLACE.to_owned()),
            command: served.command.clone(),
            open: None,
            confirm: false,
            label: String::new(),
            hint: String::new(),
        };
        let gate = WriteGate {
            records,
            actions: Arc::new(vec![action]),
            form: served.form.clone(),
            source: served.source,
            block: "empty-state".to_owned(),
            place: PLACE.to_owned(),
            after: AfterWrite::default(),
            say: Arc::new(|id: &str| id.to_owned()),
        };
        Ok(Arc::new(Self {
            id: req.window_id(),
            provider: req.provider.clone(),
            form: served.form.clone(),
            command: served.command.clone(),
            page: Mutex::new(ModuleFormPage::of(&served)),
            said,
            gate,
            observer: Mutex::new(Some(Arc::clone(&req.outcome))),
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
        lock(&self.observer).is_none()
    }

    /// The observer, taken once: whoever gets it tells the outcome; every later end finds none.
    fn take_observer(&self) -> Option<Arc<dyn FormOutcome>> {
        lock(&self.observer).take()
    }

    /// The window never opened for the person: it ends without a word to the observer.
    pub(crate) fn take_unheard(&self) {
        drop(self.take_observer());
    }

    fn tell(&self, outcome: Outcome) {
        if let Some(observer) = self.take_observer() {
            observer.done(&self.id, outcome);
        }
    }

    /// The person confirmed: the create command goes through the gate once, with the values of the editable rows.
    ///
    /// # Errors
    /// The code the module or the door refused with (also shown in the page and told to the observer as `Refused`);
    /// `host-notice-module-form-done` when the window has ended already (nothing is sent).
    pub fn confirm(&self) -> Result<(), Coded> {
        if self.ended() {
            return Err(Coded::new(MODULE_FORM_DONE));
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
                self.tell(Outcome::Confirmed);
                Ok(())
            }
            Err(why) => {
                let code = coded(&why);
                lock(&self.page).notice = Some(code.clone());
                self.tell(Outcome::Refused(code.clone()));
                Err(code)
            }
        }
    }

    /// The window was closed (by `close`, or by the person): without a confirm it is `Cancelled`; after one nothing is told again.
    pub fn cancel(&self) {
        self.tell(Outcome::Cancelled);
    }

    /// The code of an owner that cannot draw this page yet, `None` when it can: the fields of `Edit` need input widgets.
    #[must_use]
    pub fn undrawable(&self) -> Option<Coded> {
        (lock(&self.page).mode == FormMode::Edit)
            .then(|| Coded::new(MODULE_FORM_EDIT_UNSUPPORTED).with("form", self.form.clone()))
    }

    /// The key of the command the confirm runs.
    #[must_use]
    pub fn command(&self) -> &str {
        &self.command
    }
}
