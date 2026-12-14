//! The declaration a sample set hands to the host binds a command channel to the key the module declares for it (`move` ->
//! `event.move`), so what a window sends (`command_key` of the channel) is a key the command set and the rights know.
//!
//! Pattern: Specification test of the declaration (`SampleSet::declared`).

mod module_support;

use module_support::{BARS, calendar};

#[test]
fn a_command_channel_of_the_declaration_is_bound_to_the_declared_key() {
    let set = calendar(true, 1, Vec::new());
    let declared = set
        .declared
        .iter()
        .find(|d| BARS.starts_with(&d.form.name))
        .expect("the bars form");
    let bound = declared
        .map
        .iter()
        .find(|(channel, _)| channel == "move")
        .map(|(_, fields)| fields.clone());
    assert_eq!(bound, Some(vec!["event.move".to_owned()]));
}
