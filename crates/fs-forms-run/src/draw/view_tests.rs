//! Every widget the standard registry draws belongs to a block of the catalog.
//!
//! Pattern: Specification (over every package of the registry).

use fs_kernel_types::CheckedName;

use crate::components::Components;

#[test]
fn every_package_is_the_widget_of_a_block_of_the_catalog() {
    let components = Components::standard();
    assert!(
        !components.widgets().is_empty(),
        "the standard has components"
    );
    for widget in components.widgets() {
        assert!(
            crate::blocks::names_widget(widget.as_str()),
            "component {widget} matches no widget in the catalog"
        );
    }
}
