//! `capture.sample`: eight screenshots of the module `capture` (kind `Capture`), as `Capture` objects, from the data file `data/capture-sample.toml`.
//!
//! Pattern: Object Mother behind a Registry (the data are a file read at run time, this code names no capture). Departures: the file lives
//! here until the module `capture` brings its own sample (card); the map is the one of the module's `catalog/forms.json` for `tiles`
//! (copied, as `table.books` copies its file); `file` (the picture) is never filled: no picture file is in the repo, the view shows its
//! placeholder; the data have no time of their own, so there is no fixed "now".

use fs_forms_bind::{Basic, ModuleForm};
use fs_kernel_interfaces::forms::{Art, Form};
use fs_kernel_types::Zone;
use fs_objects::StoredObject;
use serde::Deserialize;
use serde_json::{Map, Value as Json};

use super::{FixedSlice, FixedSource, Names};
use crate::assemble::{label_of, module_form, object_id, wrapped};
use crate::content::{self, ContentCtx, Parts};
use crate::error::{Failure, SampleCode, fail};
use crate::spec::Span;
use crate::value::Moment;

const NAME: &str = "capture.sample";
const TYPE: &str = "Capture";
/// The fields of the kind and their basic type (`fields` of the module's `forms.json`).
const FIELDS: [(&str, Basic); 8] = [
    ("title", Basic::Text),
    ("file", Basic::Image),
    ("kind", Basic::Text),
    ("time", Basic::DateTime),
    ("nr", Basic::Number),
    ("app_name", Basic::Text),
    ("width", Basic::Number),
    ("height", Basic::Number),
];
/// Channel -> fields, the `map` of `tiles` in the module's `forms.json`.
const MAP: [(&str, &[&str]); 6] = [
    ("label", &["title"]),
    ("preview", &["file"]),
    ("kind", &["kind"]),
    ("time", &["time"]),
    ("order", &["nr"]),
    ("facts", &["app_name", "width", "height"]),
];
const FILE: &str = include_str!("../../data/capture-sample.toml");

#[derive(Deserialize)]
struct Doc {
    #[serde(default)]
    records: Vec<Map<String, Json>>,
}

/// The adapter on the sample of the module `capture`.
#[derive(Clone, Copy, Debug, Default)]
pub struct CaptureSample;

fn unsupported(what: impl Into<String>) -> Failure {
    fail(SampleCode::Unsupported, "what", what)
}

fn captures() -> Result<Vec<Map<String, Json>>, Failure> {
    let doc: Doc = toml::from_str(FILE)
        .map_err(|e| fail(SampleCode::SectionBad, "what", e.message().to_owned()))?;
    if doc.records.is_empty() {
        return Err(unsupported("the sample file has no captures"));
    }
    Ok(doc.records)
}

fn objects(form: &Form, window: Span) -> Result<Vec<StoredObject>, Failure> {
    let content = content::for_type(TYPE);
    let key = form.key();
    let mut out = Vec::new();
    for (i, json) in captures()?.into_iter().enumerate() {
        let title = json
            .get("title")
            .and_then(Json::as_str)
            .filter(|t| !t.trim().is_empty())
            .ok_or_else(|| unsupported(format!("capture {} has no title", i + 1)))?
            .to_owned();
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

/// What the module declares: the map of the module for the channels the form has (a channel the form lacks is left out), the records and
/// command channels as the generator maps them.
fn declared(form: &Form, ctx: &ContentCtx) -> Result<ModuleForm, Failure> {
    let mut declared = module_form(form, &*content::for_type(TYPE), ctx, TYPE)?;
    // The generator maps EVERY channel of the form to a field of its own (`size`, `summary`, `state`, `progress` of `tiles`); this data has no
    // such fields, and a mapped channel whose field the module does not list is `form-basic-mismatch`. An optional channel the data do
    // not fill is left unmapped (honest: nothing is made up); only the records and command channels stay.
    declared.map.retain(|(c, _)| {
        form.channel(c).is_some_and(|ch| {
            ch.arts
                .iter()
                .any(|a| matches!(a, Art::Records | Art::Command))
        })
    });
    for (channel, fields) in MAP.iter().rev() {
        if form.channel(channel).is_some() {
            let fields = fields.iter().map(|f| (*f).to_owned()).collect();
            declared.map.insert(0, ((*channel).to_owned(), fields));
        }
    }
    declared.fields = FIELDS.iter().map(|(f, b)| ((*f).to_owned(), *b)).collect();
    Ok(declared)
}

impl FixedSource for CaptureSample {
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
            fields: Vec::new(),
        };
        Ok(FixedSlice {
            objects: objects(form, *window)?,
            declared: declared(form, &ctx)?,
            ctx,
            names: Names::new(),
        })
    }
}
