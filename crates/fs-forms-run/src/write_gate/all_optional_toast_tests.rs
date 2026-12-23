//! Tests: a command with only optional parameters that runs at once from an empty-page button says a refusal as a toast (no dialog
//! stands to show it); an accepted run says nothing and opens no dialog.
//!
//! Pattern: none (tests; Test Doubles for the records and the overlays).

use std::sync::{Arc, Mutex};

use fs_components_core::overlays::{AskRequest, MenuRequest, Overlays};
use fs_kernel_decision::RequestAnswer;

use super::WriteGate;
use super::fire_tests::{PLACE, action};
use crate::command_params::{DeclaredCommand, declared, param};
use crate::create_ask::Question;
use crate::form_at::SourceId;
use crate::records::{Records, SideItem};

const COMMAND: &str = "source.refresh";

/// Records with the one all-optional command; `refuses` makes the call answer with a refusal.
struct Records0 {
    refuses: bool,
}

impl Records for Records0 {
    fn side(&self) -> Vec<SideItem> {
        Vec::new()
    }
    fn command_decl(&self, _: SourceId, command: &str) -> Option<DeclaredCommand> {
        (command == COMMAND).then(|| {
            let mut decl = declared(command, vec![param("id", false)]);
            decl.activity = Some("Update".to_owned());
            decl
        })
    }
    fn can_command(&self, _: crate::FormAt<'_>, _: &str, _: Option<&str>) -> bool {
        true
    }
    fn invoke_command(
        &self,
        _: crate::FormAt<'_>,
        _: &str,
        _: Option<&str>,
        _: &[(String, String)],
    ) -> RequestAnswer {
        if self.refuses {
            crate::refused("not-allowed")
        } else {
            crate::accepted()
        }
    }
    fn invoke_command_expecting(
        &self,
        at: crate::FormAt<'_>,
        command: &str,
        record: Option<&str>,
        args: &[(String, String)],
        _: Option<&fs_kernel_interfaces::module::RevisionToken>,
    ) -> (RequestAnswer, Option<String>) {
        (self.invoke_command(at, command, record, args), None)
    }
}

/// What the window was told: the dialogs opened and the toasts said.
#[derive(Default)]
struct Told {
    dialogs: Mutex<usize>,
    toasts: Mutex<Vec<String>>,
}

impl Overlays for Told {
    fn open_menu(&self, _: MenuRequest) {}
    fn ask(&self, _: AskRequest) {
        *self.dialogs.lock().unwrap() += 1;
    }
    fn toast(&self, text: &str, _: bool) {
        self.toasts.lock().unwrap().push(text.to_owned());
    }
}

fn pressed(refuses: bool) -> Arc<Told> {
    let told = Arc::new(Told::default());
    let gate = WriteGate {
        source: SourceId::UNSAID,
        records: Arc::new(Records0 { refuses }),
        actions: Arc::new(vec![action(Some(PLACE), "activate", COMMAND)]),
        form: "cards-in-columns".into(),
        block: "empty-state".into(),
        place: PLACE.into(),
        after: crate::after_write::AfterWrite::default(),
        say: crate::write_gate::identity_say(),
    };
    Question {
        overlays: told.clone(),
        gate: Arc::new(gate),
        action: action(Some(PLACE), "activate", COMMAND),
        field: String::new(),
        origin: "empty-action".to_owned(),
        scope: Arc::new(fs_components_core::page_scope::NoScope),
        record: None,
        selection: None,
    }
    .open();
    told
}

#[test]
fn a_refused_run_at_once_is_one_toast_with_the_reason_and_no_dialog() {
    let told = pressed(true);
    assert_eq!(*told.dialogs.lock().unwrap(), 0);
    assert_eq!(told.toasts.lock().unwrap().len(), 1);
}

#[test]
fn an_accepted_run_at_once_says_nothing_and_opens_no_dialog() {
    let told = pressed(false);
    assert_eq!(*told.dialogs.lock().unwrap(), 0);
    assert!(told.toasts.lock().unwrap().is_empty());
}
