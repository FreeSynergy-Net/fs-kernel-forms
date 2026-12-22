//! Template plus fill gives an ordinary description. Pure: no store, no catalog; the result goes through the same
//! [`LayoutDoc::check`] as every description.
//!
//! Pattern: Prototype – the template is copied, the ops of the fill change the copy, then the words that are left are filled in.

use std::collections::BTreeSet;

use crate::apply::mutate;
use crate::codes::LayoutCode;
use crate::doc::{ActionTarget, Item, LayoutDoc};
use crate::elems::{find, get};
use crate::expand_words::fill_words;
use crate::overlay::{Cause, OpKind, Value};
use crate::template_names::ParamName;
use fs_kernel_types::coded::Coded;

use super::{Fill, Template};

type Problems = Vec<Coded<LayoutCode>>;

impl Template {
    /// Copies the template and fills it: the texts of the fill, then its ops in order, then the words. A word is required
    /// exactly when it is still there after the ops; there is no default and no optional word. The `expect` of a `set` op is
    /// taken from the copy (a fill never states it).
    ///
    /// # Errors
    /// All problems at once: `fill-param-missing` (no or an empty value), `fill-param-unused` (a value for a declared word that
    /// is gone), `fill-param-unknown`, `fill-word-unknown`,
    /// `fill-op-conflict` (the op does not act; `insert` and `move` do not act yet), `import-invalid` cause `scope-invalid`.
    pub fn expand(&self, f: &Fill) -> Result<LayoutDoc, Vec<Coded<LayoutCode>>> {
        let mut out: Problems = Vec::new();
        let mut doc = self.doc.clone();
        doc.key = f.key.clone();
        doc.sample.clone_from(&f.sample);
        doc.form_by_kind.clone_from(&f.form_by_kind);
        // a template text of the same key and language gives way; twice inside the fill stays for the check
        doc.messages.retain(|x| {
            !f.messages
                .iter()
                .any(|m| (&m.v.key, &m.v.lang) == (&x.v.key, &x.v.lang))
        });
        doc.messages.extend(f.messages.iter().cloned());
        for (n, op) in (1u32..).zip(&f.ops) {
            if let Err(cause) = run(&mut doc, op) {
                out.push(
                    Coded::new(LayoutCode::FillOpConflict)
                        .with_text("op", n.to_string())
                        .with_text("cause", cause.as_str().to_string())
                        .with_text("line", op.line.to_string()),
                );
            }
        }
        drop_unfilled_actions(&mut doc, self, f);
        let left = fill_words(&mut doc, self, f, &mut out);
        self.check_values(f, &left, &mut out);
        if out.is_empty() { Ok(doc) } else { Err(out) }
    }

    /// The values against the declared words; `left` are the words found in the copy after the ops.
    fn check_values(&self, f: &Fill, left: &BTreeSet<ParamName>, out: &mut Problems) {
        let mut problem = |code, name: String| {
            out.push(
                Coded::new(code)
                    .with_text("param", name.to_string())
                    .with_text("line", 0.to_string()),
            );
        };
        for p in &self.params {
            if !left.contains(&p.name) {
                if f.names(&p.name) {
                    problem(LayoutCode::FillParamUnused, p.name.to_string());
                }
            } else if f.value(&p.name).is_none() {
                problem(LayoutCode::FillParamMissing, p.name.to_string());
            }
        }
        for name in f.undeclared(self) {
            problem(LayoutCode::FillParamUnknown, name);
        }
    }
}

/// One op with the existing applier of overlays; no person, no lock.
fn run(doc: &mut LayoutDoc, op: &Item<OpKind>) -> Result<(), Cause> {
    let mut kind = op.v.clone();
    if let OpKind::Set {
        target,
        field,
        expect,
        ..
    } = &mut kind
    {
        let node = find(doc, target).ok_or(Cause::TargetRemoved)?;
        *expect = get(&node, *field).unwrap_or(Value::None);
    }
    mutate(doc, &kind, false)
}

/// An `[[action]]` whose command is a declared word the fill gives no value is dropped: a fill without that command has no such
/// menu entry and no error (one rule for every action of every template; additive for fills written before the action existed).
fn drop_unfilled_actions(doc: &mut LayoutDoc, template: &Template, f: &Fill) {
    doc.actions.retain(|a| {
        let ActionTarget::Command { command, .. } = &a.v.target else {
            return true;
        };
        let Some(name) = command
            .strip_prefix('{')
            .and_then(|c| c.strip_suffix('}'))
            .and_then(ParamName::parse)
        else {
            return true;
        };
        !(template.params.iter().any(|p| p.name == name) && f.value(&name).is_none())
    });
}
