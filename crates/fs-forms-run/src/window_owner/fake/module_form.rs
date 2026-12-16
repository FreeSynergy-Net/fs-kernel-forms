//! The module form windows of the double: a window is a session in the table; the tests press its buttons through [`FakeWindows::press`].
//!
//! Pattern: Fake (test double) – the same contract as the real owner (`open_module_form`), held in memory.

use std::sync::Arc;

use super::FakeWindows;
use crate::module_form::{Entered, ModuleFormSession, ModuleForms};
use crate::open_module_form::{ModuleFormOpened, OpenModuleForm};
use crate::records::Records;
use crate::view::Coded;
use crate::window_owner::WindowId;

impl FakeWindows {
    /// The records of the modules this fake serves module forms from (default: none, so every form is "not served").
    #[must_use]
    pub fn serving(mut self, records: Arc<dyn Records>) -> Self {
        self.module_records = records;
        self
    }

    pub(super) fn open_form(&self, req: &OpenModuleForm) -> Result<ModuleFormOpened, Coded> {
        match self.forms.enter(Arc::clone(&self.module_records), req)? {
            Entered::New(session) | Entered::Waiting(session) => Ok(ModuleForms::handle(&session)),
        }
    }

    /// The session of an open module form window: its page, to read what the person sees.
    #[must_use]
    pub fn module_form(&self, id: &WindowId) -> Option<Arc<ModuleFormSession>> {
        self.forms.get(id)
    }

    /// The person presses Confirm in the window `id` (a test helper, only with the cargo feature `testing`: the handle of the contract has no confirm).
    ///
    /// # Errors
    /// The refusal of the module or the door (the window stays and shows it); `host-notice-window-unknown` when it is not open.
    #[cfg(feature = "testing")]
    pub fn press_confirm(&self, id: &WindowId) -> Result<(), Coded> {
        self.forms.confirm(id)
    }

    /// The person confirms the row `field` of the record form in the window `id` (a test helper): the window stays open.
    ///
    /// # Errors
    /// The refusal of the module or the door (shown on that row); `host-notice-window-unknown` when it is not open.
    #[cfg(feature = "testing")]
    pub fn press_confirm_row(&self, id: &WindowId, field: &str) -> Result<(), Coded> {
        self.forms.confirm_row(id, field)
    }
}
