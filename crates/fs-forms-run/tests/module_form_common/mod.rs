//! Shared by the tests of the module form windows: a module with ONE form that has a create command, a writer that counts the calls
//! (and can refuse), and an observer that keeps what it hears.

#![allow(dead_code)] // each test file uses a part

use std::sync::{Arc, Mutex};

use fs_forms_bind::{FormRef, ModuleForm};
use fs_forms_run::{
    Coded, DeclaredCommand, FormData, FormOutcome, FormRecords, FormRow, Invocation,
    OpenModuleForm, Outcome, WindowId, Writer,
};
use fs_types::{CheckedName, ProviderName};

pub const PROVIDER: &str = "net.freesynergy.person";

/// The module end of the write path: it keeps every call; with `refuse` set it answers that code.
#[derive(Debug, Default)]
pub struct Calls {
    pub seen: Mutex<Vec<Invocation>>,
    pub refuse: Mutex<Option<String>>,
}

impl Writer for Calls {
    fn invoke(&self, call: &Invocation) -> Result<(), Coded> {
        self.seen.lock().unwrap().push(call.clone());
        match self.refuse.lock().unwrap().clone() {
            Some(code) => Err(Coded::new(code)),
            None => Ok(()),
        }
    }

    fn reload(&self) -> Result<Vec<FormData>, Coded> {
        Ok(Vec::new())
    }
}

/// What the observer heard, with the id of the window.
#[derive(Default)]
pub struct Heard(pub Mutex<Vec<(WindowId, Outcome)>>);

impl FormOutcome for Heard {
    fn done(&self, id: &WindowId, outcome: Outcome) {
        self.0.lock().unwrap().push((id.clone(), outcome));
    }
}

impl Heard {
    pub fn outcomes(&self) -> Vec<Outcome> {
        self.0
            .lock()
            .unwrap()
            .iter()
            .map(|(_, o)| o.clone())
            .collect()
    }
}

/// A module whose form `declared` is served with the create command `command` (the person may create it).
pub fn module(
    declared: ModuleForm,
    command: DeclaredCommand,
    rows: Vec<FormRow>,
    writer: &Arc<Calls>,
) -> Arc<FormRecords> {
    let mut data = FormData::read_only(declared.clone(), rows);
    data.data_type = declared.data_type.clone();
    data.commands = vec![command.key.clone()];
    data.may = vec![command.key.clone()];
    Arc::new(FormRecords {
        provider: "person".to_owned(),
        forms: vec![data],
        writer: Some(Arc::clone(writer) as Arc<dyn Writer>),
        declared: vec![command],
        ..FormRecords::default()
    })
}

pub fn me_ref() -> FormRef {
    FormRef {
        name: "me".into(),
        major: 1,
        minor: 0,
    }
}

pub fn request(form: FormRef, heard: &Arc<Heard>) -> OpenModuleForm {
    let provider = ProviderName::parse(PROVIDER).unwrap();
    OpenModuleForm::new(provider, form, Arc::clone(heard) as Arc<dyn FormOutcome>)
}

/// The form `me@1.0` as the person module declares its map, built by hand (T8 reads the real file).
pub fn me_declared() -> ModuleForm {
    let map = [
        ("records", "Person"),
        ("id", "id"),
        ("type", "type"),
        ("create", "me.create"),
    ];
    ModuleForm {
        form: me_ref(),
        data_type: "Person".to_owned(),
        map: map
            .iter()
            .map(|(c, f)| ((*c).to_owned(), vec![(*f).to_owned()]))
            .collect(),
        fields: Vec::new(),
    }
}

/// The create command of `me` without fields.
pub fn me_create() -> DeclaredCommand {
    fs_forms_run::declared("me.create", Vec::new())
}
