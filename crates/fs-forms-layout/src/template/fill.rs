//! A fill and the questions about its values.
//!
//! Pattern: First-Class Collection – the lines of `[param]` are asked through the fill, never read as a map from outside.

use std::collections::{BTreeMap, BTreeSet};

use crate::codes::LayoutCode;
use crate::doc::{Item, LayoutDoc, MessageDoc};
use crate::ids::FrontendKey;
use crate::overlay::OpKind;
use crate::template_names::{ParamName, ParamValue};

use fs_kernel_types::coded::Coded;

use super::{Template, TemplateRef, Templates};

/// A fill: what one program says about a template.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Fill {
    uses: TemplateRef,
    /// The templates named after the first one, in order (`uses = [first, second, ..]`).
    also: Vec<TemplateRef>,
    pub(super) key: FrontendKey,
    /// `None`: the word is given with an empty value.
    values: BTreeMap<ParamName, Option<ParamValue>>,
    /// Given keys that are no word name; no template can declare them.
    strays: BTreeSet<String>,
    pub(super) ops: Vec<Item<OpKind>>,
    pub(super) messages: Vec<Item<MessageDoc>>,
    pub(super) sample: Option<String>,
    pub(super) form_by_kind: Vec<crate::doc::KindForm>,
}

impl Fill {
    /// A fill without values ([`Fill::give`]): the template it uses, program and frontend name of the result, the deviations
    /// from the template in the order they act, its texts (one with the key and language of a template text replaces it) and
    /// the section `[sample]` as text, as in [`LayoutDoc::sample`](crate::LayoutDoc::sample).
    #[must_use]
    pub fn new(
        uses: TemplateRef,
        key: FrontendKey,
        ops: Vec<Item<OpKind>>,
        messages: Vec<Item<MessageDoc>>,
        sample: Option<String>,
    ) -> Self {
        Self {
            uses,
            also: Vec::new(),
            key,
            values: BTreeMap::new(),
            strays: BTreeSet::new(),
            ops,
            messages,
            sample,
            form_by_kind: Vec::new(),
        }
    }

    /// The same fill with the rows of its `[form-by-kind."<command>"]` (which module form a command opens for a kind of record).
    #[must_use]
    pub fn with_form_by_kind(mut self, rows: Vec<crate::doc::KindForm>) -> Self {
        self.form_by_kind = rows;
        self
    }

    /// Takes one line of `[param]` as written in the file.
    pub fn give(&mut self, name: &str, value: &str) {
        if let Some(name) = ParamName::parse(name) {
            self.values.insert(name, ParamValue::parse(value));
        } else {
            self.strays.insert(name.to_owned());
        }
    }

    /// The first template it uses.
    #[must_use]
    pub fn uses(&self) -> &TemplateRef {
        &self.uses
    }

    /// The same fill that names one more template after those it names already: the templates are joined in this order
    /// ([`Template::join`]); a word that two of them declare is one word with one value.
    #[must_use]
    pub fn then_uses(mut self, next: TemplateRef) -> Self {
        self.also.push(next);
        self
    }

    /// Every template it names, in order (the first one is [`Fill::uses`]).
    pub fn uses_all(&self) -> impl Iterator<Item = &TemplateRef> {
        std::iter::once(&self.uses).chain(&self.also)
    }

    /// Finds the templates it names, joins them in order and expands the result: the one entry that turns a fill into an
    /// ordinary description.
    ///
    /// # Errors
    /// The problems of the registry (`fill-template-unknown`, `fill-template-version`), of the join (`fill-element-twice`) and of
    /// [`Template::expand`].
    pub fn expand(&self, templates: &dyn Templates) -> Result<LayoutDoc, Vec<Coded<LayoutCode>>> {
        let first = templates.find(&self.uses).map_err(|c| vec![c])?;
        let rest = self
            .also
            .iter()
            .map(|r| templates.find(r))
            .collect::<Result<Vec<_>, _>>()
            .map_err(|c| vec![c])?;
        if rest.is_empty() {
            return first.expand(self);
        }
        let joined = rest
            .into_iter()
            .try_fold(first.clone(), |all, next| all.join(next))
            .map_err(|c| vec![c])?;
        joined.expand(self)
    }

    /// The value of a word; `None` when it is not given or empty.
    #[must_use]
    pub fn value(&self, name: &ParamName) -> Option<&ParamValue> {
        self.values.get(name)?.as_ref()
    }

    /// Is there a line for this word, with or without a value?
    pub(super) fn names(&self, name: &ParamName) -> bool {
        self.values.contains_key(name)
    }

    /// What goes into a string for this word: the value, nothing for an empty one, `None` when there is no line.
    pub(crate) fn written(&self, name: &ParamName) -> Option<&str> {
        self.names(name)
            .then(|| self.value(name).map_or("", ParamValue::as_str))
    }

    /// The given keys the template does not declare, in order.
    pub(super) fn undeclared(&self, t: &Template) -> BTreeSet<String> {
        self.values
            .keys()
            .filter(|n| !t.declares(n))
            .map(ToString::to_string)
            .chain(self.strays.iter().cloned())
            .collect()
    }
}
