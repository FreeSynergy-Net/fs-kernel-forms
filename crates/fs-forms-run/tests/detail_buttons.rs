//! An `[[action]]` with the trigger `button` is a button of the `detail-page` it names (`at`), or of every detail page that reads the
//! source the action calls (no `at`): the page draws its menu lines as buttons, so the action becomes the line of the menu of the record.
//!
//! Pattern: Specification (small pure checks over the read description).

use std::path::Path;

use fs_forms_exchange::{Format, read_layout};
use fs_forms_layout::{Layout, Limits, OpenCatalog};
use fs_forms_run::view_of;

const TEXT: &str = include_str!("fixtures/choice/list-detail.toml");
const DETAIL: &str = "block:records/detail";

fn layout(text: &str) -> Layout {
    read_layout(&mut text.as_bytes(), Path::new("d.toml"), Format::Toml)
        .expect("reads")
        .check(&OpenCatalog, &Limits::declared())
        .expect("checks")
}

/// The places that have a `menu` action for `command` once the description has this button.
fn menu_places(button: &str, command: &str) -> Vec<Option<String>> {
    let view = view_of(&layout(&format!("{TEXT}\n{button}")), "en");
    view.actions
        .iter()
        .filter(|a| a.trigger == "menu" && a.command == command)
        .map(|a| a.at.clone())
        .collect()
}

#[test]
fn a_button_that_names_the_detail_is_a_line_of_its_menu() {
    let button = format!(
        "[[action]]\nelem = \"action:x\"\nat = \"{DETAIL}\"\ntrigger = \"button\"\nsource = 2\ncommand = \"person.profile.refresh\"\n"
    );
    assert_eq!(
        menu_places(&button, "person.profile.refresh"),
        [Some(DETAIL.to_owned())]
    );
}

#[test]
fn a_button_without_a_place_goes_to_the_detail_that_reads_its_source() {
    let button = |source: u32| {
        format!(
            "[[action]]\nelem = \"action:x\"\ntrigger = \"button\"\nsource = {source}\ncommand = \"person.profile.refresh\"\n"
        )
    };
    assert_eq!(
        menu_places(&button(2), "person.profile.refresh"),
        [Some(DETAIL.to_owned())]
    );
    assert_eq!(
        menu_places(&button(1), "person.profile.refresh"),
        Vec::<Option<String>>::new()
    );
}

#[test]
fn a_menu_action_of_the_place_is_never_doubled() {
    let button = format!(
        "[[action]]\nelem = \"action:x\"\nat = \"{DETAIL}\"\ntrigger = \"menu\"\nsource = 2\ncommand = \"person.profile.refresh\"\n\n[[action]]\nelem = \"action:y\"\nat = \"{DETAIL}\"\ntrigger = \"button\"\nsource = 2\ncommand = \"person.profile.refresh\"\n"
    );
    assert_eq!(menu_places(&button, "person.profile.refresh").len(), 1);
}
