//! Tests: the art of a field of a command dialog comes from the parameter of the command, never from a record field of the same name.
//! A module may type the record field `describes` as a reference while the create command takes a word (`me`) for it.
//!
//! Pattern: none (tests; a Test Double stands for the records).

use std::sync::Arc;

use fs_components_core::ask::{AskItem, AskKind};
use fs_components_core::form_write::{FormWrite, Gesture};
use fs_forms_bind::{Basic, FormRef, ModuleForm};
use fs_kernel_types::describe::{FieldDescription, TypeDescription};
use fs_kernel_types::types_capnp::BasicType;

use super::WriteGate;
use super::fire_tests::{PLACE, action};
use crate::command_params::{DeclaredCommand, declared, param};
use crate::form_at::SourceId;
use crate::form_data::FormData;
use crate::records::{Records, SideItem};

const MAKE: &str = "person.create";

/// Records whose form types `describes` as a reference and whose create command takes it as text.
struct People(Arc<Vec<FormData>>);

impl Records for People {
    fn side(&self) -> Vec<SideItem> {
        Vec::new()
    }
    fn forms(&self) -> Arc<Vec<FormData>> {
        Arc::clone(&self.0)
    }
    fn command_decl(&self, _: SourceId, command: &str) -> Option<DeclaredCommand> {
        (command == MAKE).then(|| declared(MAKE, vec![param("describes", false)]))
    }
    fn can_command(&self, _: crate::FormAt<'_>, _: &str, _: Option<&str>) -> bool {
        true
    }
}

fn people() -> People {
    let form = ModuleForm {
        form: FormRef {
            name: "single-record".into(),
            major: 1,
            minor: 0,
        },
        data_type: String::new(),
        map: vec![("fields".into(), vec!["describes".into()])],
        fields: vec![("describes".into(), Basic::Reference)],
    };
    let mut description = TypeDescription::new("Profile", "person", "", "person");
    description.fields =
        vec![FieldDescription::new("describes", BasicType::Reference).target("Person")];
    People(Arc::new(vec![
        FormData::read_only(form, Vec::new()).with_type_description(description),
    ]))
}

#[test]
fn a_text_parameter_stays_a_text_field_though_the_record_field_of_that_name_is_a_reference() {
    let gate = WriteGate {
        source: SourceId::UNSAID,
        records: Arc::new(people()),
        actions: Arc::new(vec![action(Some(PLACE), "activate", MAKE)]),
        form: "single-record".into(),
        block: "empty-state".into(),
        place: PLACE.into(),
        after: crate::after_write::AfterWrite::default(),
        say: crate::write_gate::identity_say(),
    };
    let ask = gate
        .ask_of(Gesture::new("activate"), None)
        .expect("may")
        .expect("a question");
    let [AskItem::Field(field)] = &ask.items[..] else {
        panic!("one field: {:?}", ask.items.len());
    };
    assert_eq!(field.kind, AskKind::Text);
    assert!(field.locked.is_none());
    assert_eq!(field.values, Vec::new());
}
