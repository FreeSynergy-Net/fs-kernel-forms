//! `rows` samples of the kinds of three modules (`settings.sample`, `groups.sample`, `files.sample`), each read from a data file in `data/`.
//!
//! Pattern: Object Mother behind a Registry (the data are files read at run time, this code names no setting, group or file) + Value Object
//! (`RowsSample` is one description of such a source; a new kind is a new constant, no new code). Departures: the files are copies made
//! for this crate until the modules bring their own samples (card); the map is the `rows@1.0.0` map of the module's `catalog/forms.json`
//! (label channel -> label field, `columns` -> the column fields); a channel the data do not fill (`state`, `layer`, `actions` fields …)
//! is left UNMAPPED, nothing is made up; the data have no time of their own, so there is no fixed "now".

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

#[derive(Deserialize)]
struct Doc {
    #[serde(default)]
    records: Vec<Map<String, Json>>,
}

/// One `rows` source: the name it is asked for, the AS2 type, the data file, and the map of the module's form.
#[derive(Clone, Copy, Debug)]
pub struct RowsSample {
    name: &'static str,
    data_type: &'static str,
    file: &'static str,
    /// The field that is the name of a record (`map.label` of the module).
    label: &'static str,
    /// The fields of the kind and their basic type (`fields` of the module's form).
    fields: &'static [(&'static str, Basic)],
    /// The fields of the many-valued channel (`map.columns` of the module).
    columns: &'static [&'static str],
    /// The form of ONE record of the same kind, when the module has one (`single-record`): its fields and basic types (`fields` of the
    /// module's form) and the fields of its many-valued channel (`map.fields`). `None` = the module has no such form.
    single: Option<Single>,
}

/// The `single-record` form of the module of a `rows` source (catalog/forms.json, same label field as the list).
#[derive(Clone, Copy, Debug)]
struct Single {
    fields: &'static [(&'static str, Basic)],
    shown: &'static [&'static str],
}

impl RowsSample {
    /// The settings of the module `setting`: label, columns group, key, value.
    pub const SETTINGS: Self = Self {
        name: "settings.sample",
        data_type: "Setting",
        file: include_str!("../../data/settings-sample.toml"),
        label: "label",
        fields: &[
            ("label", Basic::Text),
            ("group", Basic::Text),
            ("key", Basic::Text),
            ("value", Basic::Text),
        ],
        columns: &["group", "key", "value"],
        single: None,
    };

    /// The groups of the module `group`: label name, columns kind, members.
    pub const GROUPS: Self = Self {
        name: "groups.sample",
        data_type: "Group",
        file: include_str!("../../data/groups-sample.toml"),
        label: "name",
        fields: &[
            ("name", Basic::Text),
            ("kind", Basic::Text),
            ("members", Basic::Number),
        ],
        columns: &["kind", "members"],
        // module `group` 0.3.4, catalog/forms.json: `single-record@1.2.0` over `Group`: label `name`, `fields` = kind, description, created,
        // members (all text). The data have no description and no created date: those fields are declared and carry no value.
        single: Some(Single {
            fields: &[
                ("name", Basic::Text),
                ("kind", Basic::Text),
                ("description", Basic::Text),
                ("created", Basic::Text),
                ("members", Basic::Text),
            ],
            shown: &["kind", "description", "created", "members"],
        }),
    };

    /// The entries of the root folder of the module `files`: label name, columns kind, size, modified, type.
    pub const FILES: Self = Self {
        name: "files.sample",
        data_type: "Entry",
        file: include_str!("../../data/files-sample.toml"),
        label: "name",
        fields: &[
            ("name", Basic::Text),
            ("kind", Basic::Text),
            ("size", Basic::Number),
            ("modified", Basic::DateTime),
            ("type", Basic::Text),
        ],
        columns: &["kind", "size", "modified", "type"],
        single: None,
    };

    /// The look settings (style, scheme, font, icons, motion, accent, density, theme package) (the module `setting`): label, columns group, key, value.
    pub const LOOK: Self = Self {
        name: "look.sample",
        data_type: "Setting",
        file: include_str!("../../data/look-sample.toml"),
        label: "label",
        fields: &[
            ("label", Basic::Text),
            ("group", Basic::Text),
            ("key", Basic::Text),
            ("value", Basic::Text),
        ],
        columns: &["group", "key", "value"],
        single: None,
    };

    /// The interface-sound settings (the module `setting` (same `rows@1.0.0` Setting map); fs-module-sound has no form (idea only): label, columns group, key, value.
    pub const SOUND: Self = Self {
        name: "sound.sample",
        data_type: "Setting",
        file: include_str!("../../data/sound-sample.toml"),
        label: "label",
        fields: &[
            ("label", Basic::Text),
            ("group", Basic::Text),
            ("key", Basic::Text),
            ("value", Basic::Text),
        ],
        columns: &["group", "key", "value"],
        single: None,
    };

    /// The frontend packages (module `packages`): label, columns version, state, system.
    pub const PACKAGES: Self = Self {
        name: "packages.sample",
        data_type: "Package",
        file: include_str!("../../data/packages-sample.toml"),
        label: "label",
        fields: &[
            ("label", Basic::Text),
            ("version", Basic::Text),
            ("state", Basic::Text),
            ("system", Basic::Text),
        ],
        columns: &["version", "state", "system"],
        single: None,
    };

    /// The permit profiles (the module `setting` (same `rows@1.0.0` Setting map) as an interim: fs-module-access has no catalog and no Permit type exists yet): label, columns group, key, value.
    pub const PERMIT: Self = Self {
        name: "permit.sample",
        data_type: "Setting",
        file: include_str!("../../data/permit-sample.toml"),
        label: "label",
        fields: &[
            ("label", Basic::Text),
            ("group", Basic::Text),
            ("key", Basic::Text),
            ("value", Basic::Text),
        ],
        columns: &["group", "key", "value"],
        single: None,
    };

    /// The page-of-one-record description when `form` is the module's `single-record` form (and the module has one).
    fn single_of(&self, form: &Form) -> Option<Single> {
        self.single.filter(|_| form.name == "single-record")
    }

    fn unsupported(what: impl Into<String>) -> Failure {
        fail(SampleCode::Unsupported, "what", what)
    }

    fn records(&self) -> Result<Vec<Map<String, Json>>, Failure> {
        let doc: Doc = toml::from_str(self.file)
            .map_err(|e| fail(SampleCode::SectionBad, "what", e.message().to_owned()))?;
        if doc.records.is_empty() {
            return Err(Self::unsupported(format!(
                "the sample file of {} has no records",
                self.name
            )));
        }
        Ok(doc.records)
    }

    fn objects(&self, window: Span) -> Result<Vec<StoredObject>, Failure> {
        let content = content::for_type(self.data_type);
        let mut out = Vec::new();
        for (i, json) in self.records()?.into_iter().enumerate() {
            let name = json
                .get(self.label)
                .and_then(Json::as_str)
                .filter(|t| !t.trim().is_empty())
                .ok_or_else(|| {
                    Self::unsupported(format!("record {} has no {}", i + 1, self.label))
                })?
                .to_owned();
            let parts = Parts {
                name,
                json: json.into(),
                instants: None,
            };
            let id = object_id(self.name, window, i)?;
            // the same id in every form of the source: the list row and the page of that record are ONE record
            let iri = format!("urn:fs-sample:{}:{}", self.name, i + 1);
            out.push(wrapped(
                (id, content.content_type()),
                parts,
                (self.data_type, window),
                (&iri, None),
            ));
        }
        Ok(out)
    }

    /// What the module declares: the label channel reads the label field, the many-valued channel the columns; a channel the data never
    /// fill (`state`, `layer`) is not declared (the generator would map it to a field of its own and the host check would say
    /// `form-basic-mismatch`).
    fn declared(&self, form: &Form, ctx: &ContentCtx) -> Result<ModuleForm, Failure> {
        let fields = self.single_of(form).map_or(self.fields, |s| s.fields);
        let mut declared = module_form(
            form,
            &*content::for_type(self.data_type),
            ctx,
            self.data_type,
        )?;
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
        declared.fields = fields.iter().map(|(f, b)| ((*f).to_owned(), *b)).collect();
        if let Some(label) = &label {
            declared.map.retain(|(c, _)| c != label);
            declared
                .map
                .insert(0, (label.clone(), vec![self.label.to_owned()]));
        }
        Ok(declared)
    }
}

impl FixedSource for RowsSample {
    fn name(&self) -> &str {
        self.name
    }

    fn data_type(&self) -> &str {
        self.data_type
    }

    fn now(&self, _zone: &Zone) -> Result<Option<Moment>, Failure> {
        Ok(None)
    }

    fn fill(&self, form: &Form, window: &Span, zone: &Zone) -> Result<FixedSlice, Failure> {
        let ctx = ContentCtx {
            zone: zone.id().to_owned(),
            label: label_of(form).map(|c| c.name.clone()),
            order: None,
            fields: self
                .single_of(form)
                .map_or(self.columns, |s| s.shown)
                .iter()
                .map(|c| (*c).to_owned())
                .collect(),
        };
        Ok(FixedSlice {
            objects: self.objects(*window)?,
            declared: self.declared(form, &ctx)?,
            ctx,
            names: Names::new(),
        })
    }
}
