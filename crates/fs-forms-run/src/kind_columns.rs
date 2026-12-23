//! A command on the records of a run-time kind is asked and sent by the columns of the kind the source shows (the shapes: `shape`):
//! a template `value.<field>` (add) and a setter `field` + `value` (change) give ONE input per column, the change dialog with the
//! values the record has now and one call per changed column; `kind` is never asked, it is the scope of the source. The columns are
//! the `field.<name>` values of the kind's record in the list of kinds (`rows`, scope `kinds`), the values those of the page of
//! the kind (`Records::wire_page`). Without columns nothing changes.
//!
//! Pattern: Decorator over the port [`Records`] (the parameters, the values and the arguments of such commands, the rest delegated).

use std::sync::Arc;

use fs_kernel_interfaces::module::RevisionToken;
use fs_kernel_types::ProviderName;
use fs_objects::UndoState;

use crate::command_params::Param;
use crate::form_at::{FormAt, SourceId};
use crate::form_data::FormData;
use crate::records::{Records, SideItem};
use crate::view::Coded;
use fs_kernel_decision::RequestAnswer;
use fs_kernel_types::Clock;
use pages::Pages;
use shape::Shape;

mod pages;
mod send;
mod shape;

/// The scope that lists the kinds, and the path of a column in a page.
const KINDS: &str = "kinds";
const COLUMN: &str = "field.";

/// The records of a window over `inner`, with the scope each source of the description reads.
pub(crate) struct KindColumns {
    inner: Arc<dyn Records>,
    scopes: Vec<(u32, String)>,
    pages: Pages,
}

impl KindColumns {
    /// `inner` wrapped, or unchanged when no source names a scope.
    pub(crate) fn of(inner: Arc<dyn Records>, scopes: Vec<(u32, String)>) -> Arc<dyn Records> {
        let scopes: Vec<_> = scopes.into_iter().filter(|(_, s)| !s.is_empty()).collect();
        if scopes.is_empty() {
            return inner;
        }
        Arc::new(Self {
            inner,
            scopes,
            pages: Pages::default(),
        })
    }

    /// The kind the source shows: of `source`, or the only one when the caller does not say.
    fn kind_of(&self, source: SourceId) -> Option<(u32, &str)> {
        let hit = match self.scopes.as_slice() {
            [only] if source == SourceId::UNSAID => Some(only),
            all => all.iter().find(|(n, _)| *n == source.number()),
        };
        hit.map(|(n, s)| (*n, s.as_str()))
    }

    /// The page of `scope` of source `n` with every value, kept for a moment.
    fn page(&self, n: u32, scope: &str) -> Option<Arc<Vec<crate::WireRow>>> {
        let forms = self.inner.forms();
        let list = forms
            .iter()
            .find(|d| (d.source == 0 || d.source == n) && d.declared.form.name == "rows")?;
        let f = &list.declared.form;
        let form = format!("{}@{}.{}.0", f.name, f.major, f.minor);
        let at = FormAt::new(SourceId::from_layout(n), &form);
        self.pages.of((n, scope), self.inner.clock().now(), || {
            self.inner.wire_page(at, scope).ok().flatten()
        })
    }

    /// The names of the columns of the kind of `source`.
    fn columns(&self, source: SourceId) -> Vec<String> {
        let Some((n, kind)) = self.kind_of(source) else {
            return Vec::new();
        };
        let Some(kinds) = self.page(n, KINDS) else {
            return Vec::new();
        };
        let found = kinds.iter().find(|row| row.id == kind);
        found
            .into_iter()
            .flat_map(|row| &row.values)
            .filter_map(|(path, _)| path.strip_prefix(COLUMN))
            .map(str::to_owned)
            .collect()
    }

    /// The shape of the command, when the scope of the source is a kind the module lists (else every command stays as declared:
    /// another module's scope `rows` is no kind) and, for a shape that asks the columns, when they can be read.
    fn shape_of(&self, source: SourceId, command: &str) -> Option<Shape> {
        let (n, kind) = self.kind_of(source)?;
        let decl = self.inner.command_decl(source, command);
        // the shape first: the module is asked only about a command that could be one of them
        let shape = Shape::of(decl.as_ref(), &self.inner.command_params(source, command))?;
        let kinds = self.page(n, KINDS)?;
        kinds.iter().any(|row| row.id == kind).then_some(())?;
        (!shape.wants_columns() || !self.columns(source).is_empty()).then_some(shape)
    }

    /// The value `record` has now in `column`.
    fn current(&self, source: SourceId, record: &str, column: &str) -> Option<String> {
        let (n, kind) = self.kind_of(source)?;
        let page = self.page(n, kind)?;
        let path = format!("{COLUMN}{column}");
        let row = page.iter().find(|r| r.id == record)?;
        row.values
            .iter()
            .find(|(p, _)| *p == path)
            .map(|(_, v)| v.clone())
    }
}

impl Records for KindColumns {
    fn command_params(&self, source: SourceId, command: &str) -> Vec<Param> {
        let params = self.inner.command_params(source, command);
        let Some(shape) = self.shape_of(source, command) else {
            return params;
        };
        let columns = if shape.wants_columns() {
            self.columns(source)
        } else {
            Vec::new()
        };
        shape.asked(&params, &columns)
    }
    fn prefill(&self, at: FormAt<'_>, record: &str, field: &str) -> Vec<String> {
        let held = self.inner.prefill(at, record, field);
        if !held.is_empty() {
            return held;
        }
        self.current(at.source, record, field).into_iter().collect()
    }
    fn invoke_command(
        &self,
        at: FormAt<'_>,
        command: &str,
        record: Option<&str>,
        args: &[(String, String)],
    ) -> RequestAnswer {
        self.send(at, command, record, args, None).0
    }
    fn invoke_command_made(
        &self,
        at: FormAt<'_>,
        command: &str,
        record: Option<&str>,
        args: &[(String, String)],
    ) -> (RequestAnswer, Option<String>) {
        self.send(at, command, record, args, None)
    }
    fn invoke_command_expecting(
        &self,
        at: FormAt<'_>,
        command: &str,
        record: Option<&str>,
        args: &[(String, String)],
        expect: Option<&RevisionToken>,
    ) -> (RequestAnswer, Option<String>) {
        self.send(at, command, record, args, expect)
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
