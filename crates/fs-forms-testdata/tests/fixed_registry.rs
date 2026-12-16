//! The registry of the fixed sources names every adapter once.

use fs_forms_testdata::standard_fixed;

#[test]
fn the_registry_names_the_adapters_of_the_contracts() {
    assert_eq!(
        standard_fixed().names(),
        vec![
            "calendars.sample",
            "capture.sample",
            "events.busy-day",
            "events.sample",
            "files.sample",
            "groups.sample",
            "look.sample",
            "packages.sample",
            "permit.sample",
            "person-directory.sample",
            "settings.sample",
            "sound.sample",
            "table.books"
        ]
    );
}
