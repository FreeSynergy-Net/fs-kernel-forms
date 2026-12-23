//! Tests: a command whose parameters are ALL optional runs at once (the dialog would only ask for what the command does without,
//! "empty = all"); a required parameter, or an alternative of `one_of` that needs a choice, still asks.
//!
//! Pattern: none (tests; a Test Double stands for the records).

use std::sync::Arc;

use fs_components_core::form_write::{FormWrite, Gesture};
use fs_components_core::menu::Asks;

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
}

impl Records for Refresh {
    fn side(&self) -> Vec<SideItem> {
        Vec::new()
    }
    fn command_decl(&self, _: SourceId, command: &str) -> Option<DeclaredCommand> {
        (command == "source.refresh").then(|| {
            let mut decl = declared(command, vec![param("id", self.required)]);
            decl.activity = Some(self.activity.to_owned());
            if self.alternative {
                decl.one_of = vec![vec!["record".to_owned(), "id".to_owned()]];
            }
            decl
        })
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
    gate(records)
        .ask_of(Gesture::new("activate"), None)
        .expect("may")
        .is_some()
}

#[test]
fn a_command_with_only_optional_parameters_asks_nothing_and_its_menu_line_runs_at_once() {
    let records = || Refresh {
        required: false,
        alternative: false,
        activity: "Update",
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
    }));
}

#[test]
fn an_optional_parameter_that_is_an_alternative_of_one_of_still_asks_without_a_record() {
    assert!(asked(Refresh {
        required: false,
        alternative: true,
        activity: "Update",
    }));
}

#[test]
fn a_command_that_creates_keeps_its_dialog_however_optional_its_values_are() {
    assert!(asked(Refresh {
        required: false,
        alternative: false,
        activity: "Create",
    }));
}
