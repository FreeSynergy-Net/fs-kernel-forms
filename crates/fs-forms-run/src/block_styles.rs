//! The style sheets of the blocks a page shows. A component package brings its own sheet (the board: the grid, the cells, the
//! cards); the surface of a page must hand it to the window, or the block is drawn without its rules. The blocks name their widget in
//! the contract (`widget` = the crate); the registry the host hands in says which packages ship a sheet, so this file names no component.
//! Sheets the page always needs stay in `Page::styles`.
//!
//! Pattern: Registry lookup (the packages of the widgets of the page, through `PackageAssets`); a sheet comes once.

use fs_components_core::components::{StyleSheet, WidgetName};
use fs_kernel_types::CheckedName;

use crate::components::Components;
use crate::frame_run::run_of;
use crate::parts::Part;

/// The sheets of the widgets of `parts` that the packages of `components` ship, each once, in the order of the registry, then the
/// sheets of the frames.
pub(crate) fn of(parts: &[Part], components: &Components) -> String {
    let all: Vec<&Part> = parts.iter().flat_map(Part::walk).collect();
    let widgets: Vec<WidgetName> = all
        .iter()
        .filter_map(|p| match p {
            Part::Block { block, .. } => crate::blocks::widget_of(block),
            _ => None,
        })
        .filter_map(|w| WidgetName::parse(&w).ok())
        .collect();
    let mut frames: Vec<&str> = all
        .iter()
        .filter_map(|p| match p {
            Part::Frame { frame, .. } => Some(frame.as_str()),
            _ => None,
        })
        .collect();
    frames.sort_unstable();
    frames.dedup();
    components
        .sheets_of(&widgets)
        .into_iter()
        .map(|sheet| sheet.css().to_owned())
        .chain(frames.into_iter().map(|f| run_of(f).styles()))
        .collect()
}

/// Every sheet the packages ship: for a window that may show parts it does not know yet.
pub(crate) fn all(components: &Components) -> String {
    components
        .sheets_of(&components.widgets())
        .into_iter()
        .map(StyleSheet::css)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::{all, of};
    use crate::components::Components;
    use crate::parts::Part;
    use crate::place_info::PlaceInfo;

    fn block(name: &str) -> Part {
        Part::Block {
            name: None,
            source: crate::SourceId::UNSAID,
            place: "main".into(),
            elem: "block:x/main".into(),
            block: name.into(),
            title: None,
            text: None,
            info: PlaceInfo::default(),
        }
    }

    #[test]
    fn a_block_brings_the_sheet_its_package_ships_once_and_a_page_without_one_does_not() {
        let components = Components::standard();
        let with = of(&[block("board"), block("board")], &components);
        assert!(!with.is_empty(), "the package of the board ships a sheet");
        assert!(with.contains(".fs-board-grid"), "the grid rules are there");
        assert_eq!(
            with,
            of(&[block("board")], &components),
            "once, however many boards"
        );
        assert_eq!(of(&[block("empty-state")], &components), "");
        assert_eq!(of(&[], &components), "");
    }

    #[test]
    fn without_components_no_sheet_comes() {
        let none = Components::none();
        assert_eq!(of(&[block("board")], &none), "");
        assert_eq!(all(&none), "");
    }

    #[test]
    fn every_sheet_of_the_registry_is_in_the_window_that_may_show_any_part() {
        let components = Components::standard();
        assert!(all(&components).contains(&of(&[block("board")], &components)));
    }
}
