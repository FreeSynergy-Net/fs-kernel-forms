//! The button of the empty state and the title of its dialog say the title the module declares (its word id said through the words of
//! the module) when the description has no message under the key of the command (`task-create`): never the key.
//!
//! Pattern: none (tests).

use std::sync::Arc;

use super::offers;
use super::tests::{AT, action, ctx};

#[test]
fn a_command_without_a_message_of_the_description_says_the_title_of_the_module() {
    let mut c = ctx();
    c.say = Arc::new(|key: &str| match key {
        "planning.cmd.task-create" => "New task".to_owned(),
        other => other.to_owned(),
    });
    // the view carries the key of the command when the description has no message (`text` of `from_layout`)
    c.actions = Arc::new(vec![action("task.create", "task-create")]);
    let offered = offers(&c, "board", AT);
    assert_eq!(offered.len(), 1);
    assert_eq!(offered[0].label, "New task");
    assert_eq!(offered[0].question.action.label, "New task");
}
