//! The request to open a form that a MODULE serves, without a program description (the first start of a person has no program yet,
//! but the module person serves the form `me`). This file is the contract only: the value objects, the observer of the outcome and
//! the handle; the bodies of `FakeWindows` and `HostWindows` come later. The method itself is [`crate::WindowOwner::open_module_form`].
//!
//! Pattern: Command + Observer – the host composition TELLS the owner "open this form of this module"; the owner answers with a
//! handle and later tells the observer how it ended.

use std::fmt;
use std::sync::Arc;

use fs_forms_bind::FormRef;
use fs_kernel_types::ProviderName;

use crate::view::Coded;
use crate::window_owner::WindowId;

/// The code of an owner that cannot open a module form (the default of `WindowOwner::open_module_form` says it).
pub const MODULE_FORM_UNSUPPORTED: &str = "host-notice-module-form-unsupported";

/// How a module form window ended.
///
/// `non_exhaustive`: later outcomes only add.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Outcome {
    /// The command went through the normal write path and the module accepted it (no record id; the observer only needs "done").
    Confirmed,
    /// The window was closed without confirming.
    Cancelled,
    /// The module or the door said no; the coded notice is shown in the window too.
    Refused(Coded),
}

/// Pattern: Observer – told once when a module form window ends, with what the person decided.
pub trait FormOutcome: Send + Sync {
    /// The window `id` ended with `outcome`.
    fn done(&self, id: &WindowId, outcome: Outcome);
}

/// Pattern: Null Object – the observer that does nothing (for a caller that does not care how the window ends).
#[derive(Clone, Copy, Debug, Default)]
pub struct NoOutcome;

impl FormOutcome for NoOutcome {
    fn done(&self, _id: &WindowId, _outcome: Outcome) {}
}

/// Pattern: Value Object – the request to open the form `form` of the module `provider` in a window of its own. No scope, no
/// placement (it is always a window) and no mode: what the window shows (confirm only, or fields) is derived from the form.
#[derive(Clone)]
pub struct OpenModuleForm {
    /// The module that serves the form.
    pub provider: ProviderName,
    /// The form and the version the module declares (`me@1.0`).
    pub form: FormRef,
    /// The record of the gesture the form is about (its key), when the form is for one record.
    pub record: Option<String>,
    /// Told how the window ended.
    pub outcome: Arc<dyn FormOutcome>,
}

impl OpenModuleForm {
    /// The form `form` of `provider`; `outcome` is told how it ended.
    #[must_use]
    pub fn new(provider: ProviderName, form: FormRef, outcome: Arc<dyn FormOutcome>) -> Self {
        Self {
            provider,
            form,
            record: None,
            outcome,
        }
    }

    /// The same request for the record `record` (its key): the module form opens on exactly that record.
    #[must_use]
    pub fn for_record(mut self, record: &str) -> Self {
        self.record = Some(record.to_owned());
        self
    }

    /// The stable id of the window this request opens ([`WindowId::of_module_form`]).
    #[must_use]
    pub fn window_id(&self) -> WindowId {
        WindowId::of_module_form(&self.provider, &self.form)
    }
}

impl fmt::Debug for OpenModuleForm {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("OpenModuleForm")
            .field("provider", &self.provider)
            .field("form", &self.form)
            .field("record", &self.record)
            .finish_non_exhaustive()
    }
}

/// Pattern: Value Object – the handle of an open module form window: only its [`WindowId`]. It has NO confirm and NO submit (safety:
/// no code can confirm for the person); closing is `WindowOwner::close(id)`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ModuleFormOpened {
    id: WindowId,
}

impl ModuleFormOpened {
    /// The handle of the window `id`.
    #[must_use]
    pub fn new(id: WindowId) -> Self {
        Self { id }
    }

    /// The id of the window (for `close` and `open_now`).
    #[must_use]
    pub fn id(&self) -> &WindowId {
        &self.id
    }
}
