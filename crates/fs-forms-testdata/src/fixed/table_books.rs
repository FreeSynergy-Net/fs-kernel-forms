//! `table.books`: the ten Books of the module `table` (its `catalog/sample.toml`, kept as DATA in `data/table-books.toml`) as `Record` objects.
//!
//! Pattern: Object Mother behind a Registry (the data are a file read at run time, this code names no book). Departures: the file is a COPY of
//! the module's own sample (this crate must not depend on the module; a test compares the two when both repos are checked out); a record
//! leaves a column out when the file leaves the field out (`weight` is optional); the data have no time of their own, so there is no
//! fixed "now". The form serves the rows with the column names of the kind (`title`, `pages`, `weight`), not the generic ones of the generator.

use std::collections::BTreeMap;

use fs_forms_bind::ModuleForm;
use fs_kernel_interfaces::forms::{Art, Form};
use fs_kernel_types::Zone;
use fs_objects::StoredObject;
use serde::Deserialize;

use super::{FixedSlice, FixedSource, Names};
use crate::assemble::{label_of, module_form, object_id, wrapped};
use crate::content::{self, ContentCtx, Parts};
use crate::error::{Failure, SampleCode, fail};
use crate::spec::Span;
use crate::value::Moment;

/// The name of this source.
const NAME: &str = "table.books";
/// The AS2 type of the records of the module `table`.
const TYPE: &str = "Record";
/// The kind of the records this source serves (the file may hold more kinds).
const KIND: &str = "Books";
/// The label field (the name of the record) and the columns, in the order of the kind in the file.
const LABEL: &str = "title";
const COLUMNS: [&str; 3] = [LABEL, "pages", "weight"];
/// The sample file of the module.
const FILE: &str = include_str!("../../data/table-books.toml");

#[derive(Deserialize)]
struct Doc {
    #[serde(default)]
    records: Vec<Row>,
}

#[derive(Deserialize)]
struct Row {
    kind: String,
    #[serde(default)]
    values: BTreeMap<String, String>,
}

/// The adapter on the sample of the module `table`, kind `Books`.
#[derive(Clone, Copy, Debug, Default)]
pub struct TableBooksSample;

fn unsupported(what: impl Into<String>) -> Failure {
    fail(SampleCode::Unsupported, "what", what)
}

/// The records of the kind, in the order of the file.
fn books() -> Result<Vec<BTreeMap<String, String>>, Failure> {
    let doc: Doc = toml::from_str(FILE)
        .map_err(|e| fail(SampleCode::SectionBad, "what", e.message().to_owned()))?;
    let out: Vec<_> = doc
        .records
        .into_iter()
        .filter(|r| r.kind == KIND)
        .map(|r| r.values)
        .collect();
    if out.is_empty() {
        return Err(unsupported("the sample file has no Books"));
    }
    Ok(out)
}

fn objects(form: &Form, window: Span) -> Result<Vec<StoredObject>, Failure> {
    let content = content::for_type(TYPE);
    let key = form.key();
    let mut out = Vec::new();
    for (i, values) in books()?.into_iter().enumerate() {
        let title = values
            .get(LABEL)
            .filter(|t| !t.trim().is_empty())
            .cloned()
            .ok_or_else(|| unsupported(format!("book {} has no title", i + 1)))?;
        let json: serde_json::Map<String, serde_json::Value> = COLUMNS
            .iter()
            .filter_map(|c| Some(((*c).to_owned(), values.get(*c)?.clone().into())))
            .collect();
        let parts = Parts {
            name: title,
            json: json.into(),
            instants: None,
        };
        let id = object_id(&key, window, i)?;
        let iri = format!("urn:fs-sample:{key}:{}", i + 1);
        out.push(wrapped(
            (id, content.content_type()),
            parts,
            (TYPE, window),
            (&iri, None),
        ));
    }
    Ok(out)
}

/// What the module declares: the label channel reads `title`, the many-valued channel the three columns; a channel the data never fill
/// is not declared (no empty `state`).
fn declared(form: &Form, ctx: &ContentCtx) -> Result<ModuleForm, Failure> {
    let mut declared = module_form(form, &*content::for_type(TYPE), ctx, TYPE)?;
    let label = label_of(form).map(|c| c.name.clone());
    let keeps = |channel: &str| {
        form.channel(channel).is_some_and(|c| {
            label.as_deref() == Some(channel)
                || crate::fill::many(c)
                || c.arts
                    .iter()
                    .any(|a| matches!(a, Art::Records | Art::Command))
        })
    };
    declared.map.retain(|(c, _)| keeps(c));
    declared
        .fields
        .retain(|(f, _)| COLUMNS.contains(&f.as_str()));
    if let Some(label) = &label {
        declared.map.retain(|(c, _)| c != label);
        declared
            .map
            .insert(0, (label.clone(), vec![LABEL.to_owned()]));
        if !declared.fields.iter().any(|(f, _)| f == LABEL) {
            declared
                .fields
                .insert(0, (LABEL.to_owned(), fs_forms_bind::Basic::Text));
        }
    }
    Ok(declared)
}

impl FixedSource for TableBooksSample {
    fn name(&self) -> &str {
        NAME
    }

    #[allow(clippy::unnecessary_literal_bound)] // the port says `&str`: another source may build its type at run time
    fn data_type(&self) -> &str {
        TYPE
    }

    fn now(&self, _zone: &Zone) -> Result<Option<Moment>, Failure> {
        Ok(None)
    }

    fn fill(&self, form: &Form, window: &Span, zone: &Zone) -> Result<FixedSlice, Failure> {
        let ctx = ContentCtx {
            zone: zone.id().to_owned(),
            label: label_of(form).map(|c| c.name.clone()),
            order: None,
            fields: COLUMNS.iter().map(|c| (*c).to_owned()).collect(),
        };
        Ok(FixedSlice {
            objects: objects(form, *window)?,
            declared: declared(form, &ctx)?,
            ctx,
            names: Names::new(),
        })
    }
}
