//! A replayed input (`--steps`) never sends a command for people only: the gate refuses it with the door's code `human-only` before
//! anything reaches the module, on the command way and on the channel way; a person's own input and other commands go through.
//!
//! Pattern: none (tests).

use std::sync::{Arc, Mutex};

use fs_components_core::form_write::{FormWrite, Gesture};
use fs_kernel_decision::RequestAnswer;

use super::WriteGate;
use crate::command_params::DeclaredCommand;
use crate::records::{Records, SideItem};
use crate::replaying::Replay;
use crate::view::ActionView;
use crate::{FormAt, SourceId};

/// Records with one command that is for people only (`person`) or not, keeping what reached the module.
struct One {
    person: bool,
    sent: Mutex<Vec<String>>,
}

impl Records for One {
    fn side(&self) -> Vec<SideItem> {
        Vec::new()
    }
    fn command_decl(&self, _: SourceId, key: &str) -> Option<DeclaredCommand> {
        let mut command = crate::command_params::declared(key, Vec::new());
        command.human_only = self.person;
        Some(command)
    }
    fn channel_of(&self, _: FormAt<'_>, _command: &str) -> Option<String> {
        Some("move".to_owned())
    }
    fn can_command(&self, _: FormAt<'_>, _: &str, _: Option<&str>) -> bool {
        true
    }
    fn can_channel(&self, _: FormAt<'_>, _: &str, _: Option<&str>) -> bool {
        true
    }
    fn invoke_command(
        &self,
        _: FormAt<'_>,
        command: &str,
        _: Option<&str>,
        _: &[(String, String)],
    ) -> RequestAnswer {
        self.sent.lock().unwrap().push(command.to_owned());
        crate::accepted()
    }
    fn invoke(
        &self,
        _: FormAt<'_>,
        channel: &str,
        _: Option<&str>,
        _: &[(String, String)],
    ) -> RequestAnswer {
        self.sent.lock().unwrap().push(channel.to_owned());
        crate::accepted()
    }
}

/// The gate of one place whose one action (`trigger`) runs `me.create`.
fn gate(records: &Arc<One>, trigger: &str, block: &str) -> WriteGate {
    WriteGate {
        source: SourceId::UNSAID,
        records: Arc::clone(records) as Arc<dyn Records>,
        actions: Arc::new(vec![ActionView {
            source: SourceId::UNSAID,
            trigger: trigger.to_owned(),
            at: Some("here".to_owned()),
            command: "me.create".to_owned(),
            open: None,
            confirm: false,
            label: String::new(),
            hint: String::new(),
        }]),
        form: "me".into(),
        block: block.to_owned(),
        place: "here".into(),
        after: crate::after_write::AfterWrite::default(),
        say: crate::write_gate::identity_say(),
    }
}

fn records(person: bool) -> Arc<One> {
    Arc::new(One {
        person,
        sent: Mutex::default(),
    })
}

/// Fires the action of the place (`activate` of the empty state = the command way, `drop` of the board = the channel way).
fn fire(records: &Arc<One>, trigger: &str, block: &str) -> Result<(), String> {
    gate(records, trigger, block)
        .fire(Gesture::new(trigger).answered(), None, &[])
        .map(drop)
        .map_err(|why| why.code)
}

#[test]
fn a_replayed_input_cannot_send_a_command_for_people_only_on_either_way() {
    for (trigger, block) in [("activate", "empty-state"), ("drop", "board")] {
        let person = records(true);
        let replayed = {
            let _replay = Replay::begin();
            fire(&person, trigger, block)
        };
        assert_eq!(replayed, Err("human-only".to_owned()), "{trigger}");
        assert_eq!(person.sent.lock().unwrap().len(), 0, "{trigger}");
        assert_eq!(fire(&person, trigger, block), Ok(()), "a person may");
        assert_eq!(person.sent.lock().unwrap().len(), 1, "{trigger}");
    }
}

#[test]
fn a_replayed_input_sends_every_other_command() {
    let any = records(false);
    let _replay = Replay::begin();
    assert_eq!(fire(&any, "activate", "empty-state"), Ok(()));
    assert_eq!(any.sent.lock().unwrap().len(), 1);
}
