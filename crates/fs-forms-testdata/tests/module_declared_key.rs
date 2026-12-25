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

/// A command channel whose name makes no command key (upper case) is a coded failure of the description, never a panic.
#[test]
fn a_command_channel_that_is_no_command_key_is_a_coded_failure() {
    use fs_forms_testdata::SampleCode;
    use fs_kernel_interfaces::forms;
    use module_support::{calendar, module};

    let text = "bars-in-time@1.1.0 | Bars in time | planned | stand-in with writes\n\
        > items | records | ! | 1\n> start | time | ! | 1\n> end | time | ! | 1\n> label | text | ! | 1\n> lane | text | - | 0..1\n\
        > shift | command | - | 0..1 | start! end!\n";
    let mut form = forms::parse(text).expect("parses").remove(0);
    // the parser refuses such a name, so the fault of a hand-made description is made by hand
    for channel in &mut form.channels {
        if channel.name == "shift" {
            "Bad Name".clone_into(&mut channel.name);
        }
    }
    let failed = module(&calendar(false, 0, Vec::new()))
        .declare(&form)
        .err()
        .expect("a bad command key is refused");
    assert_eq!(failed.code(), SampleCode::KeyBad);
    assert!(
        failed.params().any(|(name, _)| name == "what"),
        "the failure names what is bad"
    );
}
