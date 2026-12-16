//! The window of a form that a MODULE serves, without a program description (OM-2, the bodies of `WindowOwner::open_module_form`):
//! what the form is (`mode`), the generic page made from it (`page`), the one session of a window with its write path and its observer
//! (`session`), and the table of the open ones that both owners share (`table`). The owners add only what is theirs: the fake counts,
//! the host shows a window.
//!
//! Pattern: Facade: this file holds the names; each part is one small file.

mod field_commands;
mod gate_of;
mod mode;
mod page;
mod record;
mod said;
mod session;
mod table;

pub use mode::FormMode;
pub use page::{ModuleFormPage, PageButton, PageRow};
pub use said::ModuleSaid;
pub use session::ModuleFormSession;
pub(crate) use table::{Entered, ModuleForms};

/// The code of a form the module does not serve (`host-notice-module-form-not-served{form, version}`).
pub const MODULE_FORM_NOT_SERVED: &str = "host-notice-module-form-not-served";
/// The code of a form without a command that creates (`host-notice-module-form-no-command{form}`).
pub const MODULE_FORM_NO_COMMAND: &str = "host-notice-module-form-no-command";
/// The code of a record form asked without a record (`host-notice-module-form-needs-record{form}`).
pub const MODULE_FORM_NEEDS_RECORD: &str = "host-notice-module-form-needs-record";
/// The code of a field that more than one command of the form claims (`host-notice-module-form-field-ambiguous{form, field}`): the
/// field stays read only and the author of the form must decide.
pub const MODULE_FORM_FIELD_AMBIGUOUS: &str = "host-notice-module-form-field-ambiguous";
/// The code of a row of a record form that cannot be changed (`host-notice-module-form-row-read-only{form, field}`): nothing is sent.
pub const MODULE_FORM_ROW_READ_ONLY: &str = "host-notice-module-form-row-read-only";
/// The code of a window that was answered already (`host-notice-module-form-done`): nothing is sent a second time.
pub const MODULE_FORM_DONE: &str = "host-notice-module-form-done";
/// The code of an owner that cannot draw the fields of a form yet (`host-notice-module-form-edit-unsupported{form}`): today only a
/// record form (the fields of a create form are drawn).
pub const MODULE_FORM_EDIT_UNSUPPORTED: &str = "host-notice-module-form-edit-unsupported";
/// The code of a `Modules` port that cannot give a module by its provider name (`host-notice-module-form-provider-unsupported`).
pub const MODULE_FORM_PROVIDER_UNSUPPORTED: &str = "host-notice-module-form-provider-unsupported";
