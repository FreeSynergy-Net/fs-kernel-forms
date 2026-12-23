//! Tests: a command whose parameters are ALL optional runs at once (the dialog would only ask for what the command does without,
//! "empty = all"); a required parameter, or an alternative of `one_of` that needs a choice, still asks.
//!
//! Pattern: none (tests; a Test Double stands for the records).

use std::sync::Arc;

use fs_components_core::form_write::{FormWrite, Gesture};
use fs_components_core::menu::Asks;

use fs_kernel_types::CheckedName as _;

use super::WriteGate;
use super::fire_tests::{PLACE, action};
use crate::command_params::{DeclaredCommand, declared, param};
use crate::form_at::SourceId;
use crate::records::{Records, SideItem};

/// Records that declare `source.refresh` with one parameter `id`, as chosen by the test.
struct Refresh {
    required: bool,
    alternative: bool,
    activity: &'static str,
    /// `Some(has_revert)`: the command is `access = delete`, with or without a command that takes it back.
    delete: Option<bool>,
    /// A default the parameter declares.
    default: Option<&'static str>,
    /// The record has a value in the field of the parameter.
    row_value: bool,
}

impl Refresh {
    /// An optional `id`, an `Update`, nothing else declared.
    fn plain() -> Self {
        Self {
            required: false,
            alternative: false,
            activity: "Update",
            delete: None,
            default: None,
            row_value: false,
        }
    }
}

impl Records for Refresh {
    fn side(&self) -> Vec<SideItem> {
        Vec::new()
    }
    fn command_decl(&self, _: SourceId, command: &str) -> Option<DeclaredCommand> {
        (command == "source.refresh").then(|| {
            let mut decl = declared(command, vec![param("id", self.required)]);
            decl.activity = Some(self.activity.to_owned());
            if let Some(has_revert) = self.delete {
                decl.access = Some(fs_module::Access::Delete);
                decl.revert = has_revert.then(|| {
                    fs_kernel_interfaces::object::CommandKey::parse("source.restore")
                        .expect("a command key")
                });
            }
            if let Some(value) = self.default {
                decl.params[0].default = vec![value.to_owned()];
            }
            if self.alternative {
                decl.one_of = vec![vec!["record".to_owned(), "id".to_owned()]];
            }
            decl
        })
    }
    fn prefill(&self, _: crate::FormAt<'_>, _: &str, _: &str) -> Vec<String> {
        if self.row_value {
            vec!["kept".to_owned()]
        } else {
            Vec::new()
        }
    }
    fn can_command(&self, _: crate::FormAt<'_>, _: &str, _: Option<&str>) -> bool {
        true
    }
}

fn gate(records: Refresh) -> WriteGate {
    WriteGate {
        source: SourceId::UNSAID,
        records: Arc::new(records),
        actions: Arc::new(vec![
            action(Some(PLACE), "activate", "source.refresh"),
            action(Some(PLACE), "menu", "source.refresh"),
        ]),
        form: "single-record".into(),
        block: "empty-state".into(),
        place: PLACE.into(),
        after: crate::after_write::AfterWrite::default(),
        say: crate::write_gate::identity_say(),
    }
}

fn asked(records: Refresh) -> bool {
    asked_on(records, None, false)
}

/// Whether choosing the command on `record` (`confirm` = the description asks first) asks anything.
fn asked_on(records: Refresh, record: Option<&str>, confirm: bool) -> bool {
    let mut gate = gate(records);
    if confirm {
        let mut acts: Vec<_> = gate.actions.iter().cloned().collect();
        for a in &mut acts {
            a.confirm = true;
        }
        gate.actions = Arc::new(acts);
    }
    gate.ask_of(Gesture::new("activate"), record)
        .expect("may")
        .is_some()
}

#[test]
fn a_command_with_only_optional_parameters_asks_nothing_and_its_menu_line_runs_at_once() {
    let records = || Refresh {
        required: false,
        alternative: false,
        activity: "Update",
        ..Refresh::plain()
    };
    assert!(!asked(records()));
    let lines = gate(records()).menu_lines(None);
    assert_eq!(lines[0].asks, Asks::None);
}

#[test]
fn a_required_parameter_still_asks() {
    assert!(asked(Refresh {
        required: true,
        alternative: false,
        activity: "Update",
        ..Refresh::plain()
    }));
}

#[test]
fn an_optional_parameter_that_is_an_alternative_of_one_of_still_asks_without_a_record() {
    assert!(asked(Refresh {
        required: false,
        alternative: true,
        activity: "Update",
        ..Refresh::plain()
    }));
}

#[test]
fn a_command_that_creates_keeps_its_dialog_however_optional_its_values_are() {
    assert!(asked(Refresh {
        required: false,
        alternative: false,
        activity: "Create",
        ..Refresh::plain()
    }));
}

#[test]
fn an_access_delete_command_with_a_revert_and_only_optional_parameters_still_asks() {
    let delete = |has_revert| Refresh {
        delete: Some(has_revert),
        ..Refresh::plain()
    };
    assert!(
        asked(delete(true)),
        "a revert does not make a delete run unasked"
    );
    let gate = gate(delete(true));
    assert_eq!(gate.menu_lines(None)[0].asks, Asks::Fields);
}

#[test]
fn an_access_delete_command_without_a_revert_and_only_optional_parameters_still_asks() {
    assert!(asked(Refresh {
        delete: Some(false),
        ..Refresh::plain()
    }));
}

#[test]
fn an_optional_parameter_with_a_non_empty_default_still_asks() {
    assert!(asked(Refresh {
        default: Some("all"),
        ..Refresh::plain()
    }));
}

#[test]
fn an_optional_parameter_the_record_has_a_value_for_still_asks() {
    assert!(asked_on(
        Refresh {
            row_value: true,
            ..Refresh::plain()
        },
        Some("row-1"),
        false
    ));
}

#[test]
fn a_command_the_description_confirms_still_asks_though_its_parameters_are_optional() {
    assert!(asked_on(Refresh::plain(), None, true));
}
