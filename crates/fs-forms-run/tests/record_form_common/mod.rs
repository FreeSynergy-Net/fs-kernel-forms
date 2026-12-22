//! Shared by the tests of the record form: the REAL `ai-settings` declaration and a module double that holds one record.

#![allow(dead_code)]

use std::sync::{Arc, Mutex};

use fs_forms_bind::{Basic, FormRef, ModuleForm};
use fs_forms_run::{
    Access, Coded, DeclaredCommand, FakeWindows, FormData, FormRecords, FormRow, Invocation,
    NoOutcome, OpenModuleForm, TestCatalog, WindowId, WindowOwner, Writer, declared, param,
};
use fs_kernel_types::{CheckedName, ProviderName};
use serde_json::Value;

pub const FORMS: &str = include_str!("../fixtures/person-ai/forms.json");
pub const COMMANDS: &str = include_str!("../fixtures/person-ai/commands.json");
pub const RECORD: &str = "urn:uuid:ai-1";
pub const FIELDS: [&str; 5] = ["name", "holder", "transport", "model", "role"];

fn word(v: &Value) -> String {
    v.as_str().expect("a word").to_owned()
}

/// The entry `ai-settings` of `forms.json`.
pub fn form() -> ModuleForm {
    let all: Value = serde_json::from_str(FORMS).expect("json");
    let e = all
        .as_array()
        .unwrap()
        .iter()
        .find(|e| e["name"] == "ai-settings")
        .expect("the form ai-settings");
    ModuleForm {
        form: FormRef {
            name: "ai-settings".into(),
            major: 1,
            minor: 0,
        },
        data_type: word(&e["type"]),
        map: e["map"]
            .as_object()
            .unwrap()
            .iter()
            .map(|(c, f)| (c.clone(), vec![word(f)]))
            .collect(),
        fields: e["fields"]
            .as_object()
            .unwrap()
            .iter()
            .map(|(f, _)| (f.clone(), Basic::Text))
            .collect(),
    }
}

/// The REAL declarations of the commands `person.ai.*` that change something (access, activity, parameters as the file says).
pub fn commands() -> Vec<DeclaredCommand> {
    let all: Value = serde_json::from_str(COMMANDS).expect("json");
    all["commands"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|c| word(&c["capability"]).starts_with("person.ai."))
        .map(|c| {
            let params = c["params"]
                .as_array()
                .unwrap()
                .iter()
                .map(|p| param(&word(&p["path"]), false))
                .collect();
            let mut d = declared(&word(&c["capability"]), params);
            d.access = Some(Access::from_word(&word(&c["access"])));
            d.activity = Some(word(&c["activity"]));
            d
        })
        .collect()
}

/// The state of the one record in the double module: the writer changes it and bumps the revision.
#[derive(Debug)]
pub struct Module {
    pub values: Mutex<Vec<(String, String)>>,
    pub revision: Mutex<u32>,
    pub seen: Mutex<Vec<Invocation>>,
    pub refuse: Mutex<Option<String>>,
    pub may: Vec<String>,
    pub form: ModuleForm,
    pub commands: Vec<DeclaredCommand>,
}

impl Module {
    pub fn data(&self) -> FormData {
        let values = self.values.lock().unwrap().clone();
        let pairs: Vec<(&str, &str)> = values
            .iter()
            .map(|(k, v)| (k.as_str(), v.as_str()))
            .collect();
        let mut row = FormRow::of(RECORD, &pairs);
        row.may.clone_from(&self.may);
        let mut data = FormData::read_only(self.form.clone(), vec![row]);
        "Profile".clone_into(&mut data.data_type);
        data.commands = self.commands.iter().map(|c| c.key.to_string()).collect();
        data.revisions = vec![(
            RECORD.to_owned(),
            fs_kernel_interfaces::module::RevisionToken::from_wire_text(
                &self.revision.lock().unwrap().to_string(),
            )
            .expect("a token"),
        )];
        data
    }
}

impl Writer for Module {
    fn invoke(&self, call: &Invocation) -> Result<(), Coded> {
        self.seen.lock().unwrap().push(call.clone());
        if let Some(code) = self.refuse.lock().unwrap().clone() {
            return Err(Coded::new(code));
        }
        for (field, value) in &call.args {
            let mut values = self.values.lock().unwrap();
            if let Some(slot) = values.iter_mut().find(|(k, _)| k == field) {
                slot.1.clone_from(value);
            }
        }
        *self.revision.lock().unwrap() += 1;
        Ok(())
    }

    fn reload(&self) -> Result<Vec<FormData>, Coded> {
        Ok(vec![self.data()])
    }

    fn page(&self, _form: &str, scope: &str) -> Result<Option<Vec<FormRow>>, Coded> {
        Ok(Some(if scope == RECORD {
            self.data().rows
        } else {
            Vec::new()
        }))
    }
}

/// The module of the real declaration, with the commands the record lists in `may`.
pub fn real(may: &[&str]) -> (Arc<Module>, Arc<FormRecords>) {
    with(form(), commands(), may)
}

pub fn with(
    form: ModuleForm,
    commands: Vec<DeclaredCommand>,
    may: &[&str],
) -> (Arc<Module>, Arc<FormRecords>) {
    let values = [
        ("name", "Ada"),
        ("holder", "urn:uuid:person-9"),
        ("transport", "local"),
        ("model", "small"),
        ("role", "helper"),
    ];
    let module = Arc::new(Module {
        values: Mutex::new(
            values
                .iter()
                .map(|(k, v)| ((*k).to_owned(), (*v).to_owned()))
                .collect(),
        ),
        revision: Mutex::new(1),
        seen: Mutex::new(Vec::new()),
        refuse: Mutex::new(None),
        may: may.iter().map(|m| (*m).to_owned()).collect(),
        form,
        commands: commands.clone(),
    });
    let records = Arc::new(FormRecords {
        provider: "person".to_owned(),
        forms: vec![module.data()],
        writer: Some(Arc::clone(&module) as Arc<dyn Writer>),
        declared: commands,
        ..FormRecords::default()
    });
    (module, records)
}

pub const ALL: [&str; 4] = [
    "person.ai.rename",
    "person.ai.set-transport",
    "person.ai.set-model",
    "person.ai.set-role",
];

pub fn request(record: Option<&str>) -> OpenModuleForm {
    let provider = ProviderName::parse("net.freesynergy.person").unwrap();
    let form = FormRef {
        name: "ai-settings".into(),
        major: 1,
        minor: 0,
    };
    let req = OpenModuleForm::new(provider, form, Arc::new(NoOutcome));
    record.map_or(req.clone(), |r| req.for_record(r))
}

pub fn open(records: Arc<FormRecords>) -> (FakeWindows, WindowId) {
    let fake = FakeWindows::new(TestCatalog::default()).serving(records);
    let id = fake
        .open_module_form(request(Some(RECORD)))
        .expect("the record form opens")
        .id()
        .clone();
    (fake, id)
}

pub fn editable(fake: &FakeWindows, id: &WindowId) -> Vec<(String, bool)> {
    let page = fake.module_form(id).unwrap().page();
    let mut rows: Vec<_> = page
        .rows
        .iter()
        .map(|r| (r.name.clone(), r.editable))
        .collect();
    rows.sort();
    rows
}

pub fn all_read_only(fake: &FakeWindows, id: &WindowId) -> bool {
    editable(fake, id).iter().all(|(_, e)| !e)
}
