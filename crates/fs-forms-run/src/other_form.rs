//! A command that opens a MODULE form instead of its own dialog (`[form-by-kind]`): the port the host gives, the adapter over the window
//! owner, and the value the records hand to the gate. Opening goes through the one existing path, `WindowOwner::open_module_form`; the
//! form is shown in a window of its own and its confirm is a normal write of the person (rights stay in the door).
//!
//! Pattern: Port ([`ModuleFormOpener`]) with an Adapter over [`WindowOwner`]; [`OtherForm`] is a Value Object the gate TELLS to open.

use std::fmt;
use std::sync::Arc;

use fs_forms_bind::FormRef;
use fs_kernel_types::ProviderName;

use crate::open_module_form::{NoOutcome, OpenModuleForm};
use crate::view::Coded;
use crate::window_owner::WindowOwner;

/// The host side of "open this form of this module": no state, no answer about how the window ended (the form is the module's).
pub trait ModuleFormOpener: Send + Sync {
    /// Opens `form` of the module `provider` in a window of its own, for the record `record` of the gesture.
    ///
    /// # Errors
    /// The code of the owner (`host-notice-module-form-*`).
    fn open(&self, provider: &ProviderName, form: &FormRef, record: &str) -> Result<(), Coded>;
}

/// The opener the window owner is: the request of [`WindowOwner::open_module_form`] without an observer.
pub struct OwnerOpener(pub Arc<dyn WindowOwner>);

impl ModuleFormOpener for OwnerOpener {
    fn open(&self, provider: &ProviderName, form: &FormRef, record: &str) -> Result<(), Coded> {
        let request = OpenModuleForm::new(provider.clone(), form.clone(), Arc::new(NoOutcome))
            .for_record(record);
        self.0.open_module_form(request).map(|_| ())
    }
}

/// The form a command opens for a record: told to open, it opens and says why not.
#[derive(Clone)]
pub struct OtherForm {
    provider: ProviderName,
    form: FormRef,
    record: String,
    opener: Arc<dyn ModuleFormOpener>,
}

impl OtherForm {
    /// The form `form` of `provider` for the record `record`, opened through `opener`.
    #[must_use]
    pub fn new(
        provider: ProviderName,
        form: FormRef,
        record: &str,
        opener: Arc<dyn ModuleFormOpener>,
    ) -> Self {
        Self {
            provider,
            form,
            record: record.to_owned(),
            opener,
        }
    }

    /// Opens the form.
    ///
    /// # Errors
    /// The code of the opener.
    pub fn open(&self) -> Result<(), Coded> {
        self.opener.open(&self.provider, &self.form, &self.record)
    }

    /// The form that is opened.
    #[must_use]
    pub fn form(&self) -> &FormRef {
        &self.form
    }
}

impl fmt::Debug for OtherForm {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("OtherForm")
            .field("provider", &self.provider)
            .field("form", &self.form)
            .field("record", &self.record)
            .finish_non_exhaustive()
    }
}
