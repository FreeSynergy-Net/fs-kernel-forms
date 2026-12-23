//! The records of a window whose description has `[form-by-kind]`: for a command with a row and a record whose channel `mark` names
//! that kind, [`Records::other_form`] answers the module form to open; everything else is the inner records, unchanged. The gate and
//! the dialog of a menu line ask `other_form` before they build their own dialog, so a menu line, the toolbar and the page of the
//! record take the same way. No kind and no command is known here: the rows are the description's.
//!
//! Pattern: Decorator over the port [`Records`] (one question added, the rest delegated).

use std::sync::Arc;

use fs_kernel_interfaces::forms::{MARK_CHANNEL, MarkKey};
use fs_kernel_types::{CheckedName as _, ProviderName};
use fs_objects::UndoState;

use crate::form_at::FormAt;
use crate::form_data::FormData;
use crate::kind_forms::KindForms;
use crate::other_form::{ModuleFormOpener, OtherForm};
use crate::records::{Records, SideItem};
use crate::view::Coded;
use fs_kernel_decision::RequestAnswer;
use fs_kernel_types::Clock;

/// The records of a window over `inner`: the same, plus the module forms of `kinds` opened through `opener`.
pub(crate) struct ByKindRecords {
    inner: Arc<dyn Records>,
    kinds: KindForms,
    opener: Arc<dyn ModuleFormOpener>,
}

/// The records of a window: wrapped when the description has rows and the host can open a module form, else unchanged (the normal
/// dialog of the command stays).
pub(crate) fn of_window(
    records: Arc<dyn Records>,
    layout: Option<&fs_forms_layout::Layout>,
    opener: Option<Arc<dyn ModuleFormOpener>>,
) -> Arc<dyn Records> {
    let kinds = layout
        .map(|l| KindForms::of(l, &mut Vec::new()))
        .unwrap_or_default();
    with_kinds(records, &kinds, opener)
}

/// The records of a window the host opens: the settings reach first, then the module forms of `[form-by-kind]`.
pub(crate) fn of_host(
    records: Arc<dyn Records>,
    view: &crate::view::View,
    layout: Option<&fs_forms_layout::Layout>,
    sources: &dyn crate::Sources,
) -> Arc<dyn Records> {
    let records =
        crate::settings_records::of_window(records, view, layout, sources.window_settings_reach());
    let scopes = view.wants_or_ranges();
    let scopes = scopes.iter().map(|w| (w.n, w.scope.clone())).collect();
    let records = crate::kind_columns::KindColumns::of(records, scopes);
    of_window(records, layout, sources.module_form_opener())
}

/// The same for rows already read (tests, a host that holds them).
pub(crate) fn with_kinds(
    records: Arc<dyn Records>,
    kinds: &KindForms,
    opener: Option<Arc<dyn ModuleFormOpener>>,
) -> Arc<dyn Records> {
    match opener {
        Some(opener) if !kinds.is_empty() => Arc::new(ByKindRecords {
            inner: records,
            kinds: kinds.clone(),
            opener,
        }),
        _ => records,
    }
}

impl ByKindRecords {
    /// The kind of `record` as the module marks it (its channel `mark`), in the data of the source of `at`.
    fn mark_of(&self, at: FormAt<'_>, record: &str) -> Option<MarkKey> {
        let forms = self.inner.forms();
        let row = forms
            .iter()
            .filter(|d| {
                d.source == 0
                    || at.source == crate::SourceId::UNSAID
                    || d.source == at.source.number()
            })
            .flat_map(|d| &d.rows)
            .find(|r| r.key == record)?;
        MarkKey::parse(row.get(MARK_CHANNEL)?).ok()
    }
}

impl Records for ByKindRecords {
    fn other_form(&self, at: FormAt<'_>, command: &str, record: Option<&str>) -> Option<OtherForm> {
        if !self.kinds.names(command) {
            return self.inner.other_form(at, command, record);
        }
        let record = record?;
        let form = self.kinds.form_for(command, &self.mark_of(at, record)?)?;
        let provider: ProviderName = self.inner.provider()?;
        Some(OtherForm::new(
            provider,
            form.clone(),
            record,
            self.opener.clone(),
        ))
    }
    fn provider(&self) -> Option<ProviderName> {
        self.inner.provider()
    }
    crate::delegate_gestures_core!(me => me.inner);
    fn forms(&self) -> Arc<Vec<FormData>> {
        self.inner.forms()
    }
    fn side(&self) -> Vec<SideItem> {
        self.inner.side()
    }
    fn module_words(&self) -> Option<Arc<dyn crate::module_words::ModuleWords>> {
        self.inner.module_words()
    }
    fn history(&self) -> UndoState {
        self.inner.history()
    }
    fn step_back(&self, redo: bool) -> RequestAnswer {
        self.inner.step_back(redo)
    }
    fn changed(&self) -> u64 {
        self.inner.changed()
    }
    fn reread(&self) -> Result<(), Coded> {
        self.inner.reread()
    }
    fn clock(&self) -> Arc<dyn Clock> {
        self.inner.clock()
    }
    fn is_sample(&self) -> bool {
        self.inner.is_sample()
    }
    fn stale(&self) -> Option<String> {
        self.inner.stale()
    }
    fn source_problems(&self) -> Vec<(u32, Coded)> {
        self.inner.source_problems()
    }
    fn unavailable(&self) -> Option<String> {
        self.inner.unavailable()
    }
}

#[cfg(test)]
mod tests;
