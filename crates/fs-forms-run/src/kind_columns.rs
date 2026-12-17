//! A command with a template parameter (`value.<field>`: kinds are made at run time) is asked with ONE input per column of
//! the kind the source shows. The columns are the `field.<name>` values of the record of the kinds list (`rows`, scope `kinds`)
//! whose id is the source's scope; the parameter `kind` is that scope, sent and never asked. Without columns nothing changes.
//!
//! Pattern: Decorator over the port [`Records`] (the parameters and the arguments of template commands, the rest delegated).

use std::sync::Arc;

use fs_interfaces::module::RevisionToken;
use fs_kernel_decision::RequestAnswer;
use fs_objects::UndoState;
use fs_types::ProviderName;

use crate::clock::Clock;
use crate::command_params::Param;
use crate::form_at::{FormAt, SourceId};
use crate::form_data::FormData;
use crate::records::{Records, SideItem};
use crate::view::Coded;

/// The end of a template parameter's name; the parameter that names the kind; the scope that lists the kinds.
const TEMPLATE: &str = ".<field>";
const KIND: &str = "kind";
const KINDS: &str = "kinds";
const COLUMN: &str = "field.";

/// The records of a window over `inner`, with the scope each source of the description reads.
pub(crate) struct KindColumns {
    inner: Arc<dyn Records>,
    scopes: Vec<(u32, String)>,
}

impl KindColumns {
    /// `inner` wrapped, or unchanged when no source names a scope.
    pub(crate) fn of(inner: Arc<dyn Records>, scopes: Vec<(u32, String)>) -> Arc<dyn Records> {
        let scopes: Vec<_> = scopes.into_iter().filter(|(_, s)| !s.is_empty()).collect();
        if scopes.is_empty() {
            return inner;
        }
        Arc::new(Self { inner, scopes })
    }

    /// The kind the source shows: of `source`, or the only one when the caller does not say.
    fn kind_of(&self, source: SourceId) -> Option<(u32, &str)> {
        let hit = match self.scopes.as_slice() {
            [only] if source == SourceId::UNSAID => Some(only),
            all => all.iter().find(|(n, _)| *n == source.number()),
        };
        hit.map(|(n, s)| (*n, s.as_str()))
    }

    /// The names of the columns of the kind of `source`, read from the module now.
    fn columns(&self, source: SourceId) -> Vec<String> {
        let Some((n, kind)) = self.kind_of(source) else {
            return Vec::new();
        };
        let forms = self.inner.forms();
        let Some(list) = forms
            .iter()
            .find(|d| (d.source == 0 || d.source == n) && d.declared.form.name == "rows")
        else {
            return Vec::new();
        };
        let f = &list.declared.form;
        let form = format!("{}@{}.{}.0", f.name, f.major, f.minor);
        let at = FormAt::new(SourceId::from_layout(n), &form);
        let rows = self.inner.wire_page(at, KINDS).ok().flatten();
        rows.into_iter()
            .flatten()
            .find(|row| row.id == kind)
            .map(|row| {
                row.values
                    .iter()
                    .filter_map(|(path, _)| path.strip_prefix(COLUMN))
                    .map(str::to_owned)
                    .collect()
            })
            .unwrap_or_default()
    }

    /// `params` with each template replaced by one parameter per column; `None` = no template or no columns.
    fn expanded(&self, source: SourceId, params: &[Param]) -> Option<Vec<Param>> {
        if !params.iter().any(|p| p.name.ends_with(TEMPLATE)) {
            return None;
        }
        let columns = self.columns(source);
        if columns.is_empty() {
            return None;
        }
        let mut out = Vec::new();
        for p in params.iter().filter(|p| p.name != KIND) {
            let Some(prefix) = p.name.strip_suffix(TEMPLATE) else {
                out.push(p.clone());
                continue;
            };
            for column in &columns {
                let mut one = p.clone();
                one.name = format!("{prefix}.{column}");
                one.label = Some(format!("{COLUMN}{column}"));
                one.hint = None;
                out.push(one);
            }
        }
        Some(out)
    }

    /// The arguments of the call: for a template command the empty ones are left out and the kind is added.
    fn filled(
        &self,
        source: SourceId,
        command: &str,
        args: &[(String, String)],
    ) -> Vec<(String, String)> {
        let template = self
            .inner
            .command_params(source, command)
            .iter()
            .any(|p| p.name.ends_with(TEMPLATE));
        let mut out = args.to_vec();
        if let Some((_, kind)) = self.kind_of(source).filter(|_| template) {
            out.retain(|(name, value)| !(value.is_empty() && name.contains('.')));
            if !out.iter().any(|(name, _)| name == KIND) {
                out.push((KIND.to_owned(), kind.to_owned()));
            }
        }
        out
    }
}

impl Records for KindColumns {
    fn command_params(&self, source: SourceId, command: &str) -> Vec<Param> {
        let params = self.inner.command_params(source, command);
        self.expanded(source, &params).unwrap_or(params)
    }
    fn invoke_command(
        &self,
        at: FormAt<'_>,
        command: &str,
        record: Option<&str>,
        args: &[(String, String)],
    ) -> RequestAnswer {
        let args = self.filled(at.source, command, args);
        self.inner.invoke_command(at, command, record, &args)
    }
    fn invoke_command_made(
        &self,
        at: FormAt<'_>,
        command: &str,
        record: Option<&str>,
        args: &[(String, String)],
    ) -> (RequestAnswer, Option<String>) {
        let args = self.filled(at.source, command, args);
        self.inner.invoke_command_made(at, command, record, &args)
    }
    fn invoke_command_expecting(
        &self,
        at: FormAt<'_>,
        command: &str,
        record: Option<&str>,
        args: &[(String, String)],
        expect: Option<&RevisionToken>,
    ) -> (RequestAnswer, Option<String>) {
        let args = self.filled(at.source, command, args);
        self.inner
            .invoke_command_expecting(at, command, record, &args, expect)
    }
    fn command_of(&self, at: crate::FormAt<'_>, channel: &str) -> Option<String> {
        self.inner.command_of(at, channel)
    }
    fn channel_of(&self, at: crate::FormAt<'_>, command: &str) -> Option<String> {
        self.inner.channel_of(at, command)
    }
    fn can_channel(&self, at: crate::FormAt<'_>, channel: &str, record: Option<&str>) -> bool {
        self.inner.can_channel(at, channel, record)
    }
    fn invoke(
        &self,
        at: crate::FormAt<'_>,
        channel: &str,
        record: Option<&str>,
        values: &[(String, String)],
    ) -> crate::RequestAnswer {
        self.inner.invoke(at, channel, record, values)
    }
    fn invoke_made(
        &self,
        at: crate::FormAt<'_>,
        channel: &str,
        record: Option<&str>,
        values: &[(String, String)],
    ) -> (crate::RequestAnswer, Option<String>) {
        self.inner.invoke_made(at, channel, record, values)
    }
    fn can_command(&self, at: crate::FormAt<'_>, command: &str, record: Option<&str>) -> bool {
        self.inner.can_command(at, command, record)
    }
    fn revision(&self, at: crate::FormAt<'_>, record: &str) -> Option<crate::RevisionToken> {
        self.inner.revision(at, record)
    }
    fn naming_field(&self, at: crate::FormAt<'_>) -> Option<String> {
        self.inner.naming_field(at)
    }
    fn can_revert(&self, source: crate::SourceId, command: &str) -> bool {
        self.inner.can_revert(source, command)
    }
    fn command_decl(
        &self,
        source: crate::SourceId,
        command: &str,
    ) -> Option<crate::DeclaredCommand> {
        self.inner.command_decl(source, command)
    }
    fn asked(
        &self,
        at: crate::FormAt<'_>,
        record: Option<&str>,
        ask: crate::CommandAsk,
    ) -> Result<crate::CommandAsk, crate::WriteRefused> {
        self.inner.asked(at, record, ask)
    }
    fn prefill(&self, at: crate::FormAt<'_>, record: &str, field: &str) -> Vec<String> {
        self.inner.prefill(at, record, field)
    }
    fn dialogs(&self, at: crate::FormAt<'_>) -> Option<crate::OpenDialogs> {
        self.inner.dialogs(at)
    }
    fn rescope(&self, scope: &str, chosen: Option<&str>) -> bool {
        self.inner.rescope(scope, chosen)
    }
    fn open_scope(&self, at: crate::FormAt<'_>, scope: &str) -> crate::RequestAnswer {
        self.inner.open_scope(at, scope)
    }
    fn page(
        &self,
        at: crate::FormAt<'_>,
        scope: &str,
    ) -> Result<Option<Vec<crate::FormRow>>, crate::Coded> {
        self.inner.page(at, scope)
    }
    fn wire_page(
        &self,
        at: crate::FormAt<'_>,
        scope: &str,
    ) -> Result<Option<Vec<crate::WireRow>>, crate::Coded> {
        self.inner.wire_page(at, scope)
    }
    fn names_port(&self) -> std::sync::Arc<dyn crate::Names> {
        self.inner.names_port()
    }
    fn other_form(
        &self,
        at: FormAt<'_>,
        command: &str,
        record: Option<&str>,
    ) -> Option<crate::OtherForm> {
        self.inner.other_form(at, command, record)
    }
    fn provider(&self) -> Option<ProviderName> {
        self.inner.provider()
    }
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
