//! The coding layout (shape of the coming program fs-code, `fixtures/coding/coding-layout.toml`): a sidebar on the left, the code
//! editor in the centre, a tab row with `runs` and `workflows` at the BOTTOM (`split` row, `split` column, `tabs` with
//! `position = "bottom"`). One check reads and validates the description; one drawn run (offscreen, `Headless`) measures the
//! places of the three regions. Where the machine has no graphics adapter the drawn test says so and ends green.
//!
//! Pattern: Specification (checks over the read description) and Facade over `Headless` (`drawn_common`).

#[allow(dead_code)] // this binary uses only the open window
mod drawn_common;
mod sample_source;
mod unmarked;

use std::path::Path;
use std::sync::Arc;

use fs_forms_exchange::{Format, read_layout};
use fs_forms_layout::{Limits, OpenCatalog};
use fs_forms_run::{
    Blocks, CatalogBlockForms, FormData, HostState, Node, Records, SideItem, compose, view_of,
};
use fs_forms_testdata::SampleSpec;
use sample_source::records_scoped;

/// One sample module per source of the description, as in `split_picture.rs`; forms numbered by their source.
struct PerSource(Vec<Arc<dyn Records>>, Vec<u32>);

impl Records for PerSource {
    fn side(&self) -> Vec<SideItem> {
        Vec::new()
    }
    fn module_words(&self) -> Option<Arc<dyn fs_forms_run::ModuleWords>> {
        self.0[0].module_words()
    }
    fn forms(&self) -> Arc<Vec<FormData>> {
        let mut all = Vec::new();
        for (records, n) in self.0.iter().zip(&self.1) {
            for form in records.forms().iter() {
                let mut form = form.clone();
                form.source = *n;
                all.push(form);
            }
        }
        Arc::new(all)
    }
}

fn per_source(text: &str) -> Arc<dyn Records> {
    let layout = read_layout(&mut text.as_bytes(), Path::new("c.toml"), Format::Toml)
        .expect("reads")
        .check(&OpenCatalog, &Limits::declared())
        .expect("checks");
    let sample = layout.doc().sample.clone();
    let specs = SampleSpec::from_description(&layout, &CatalogBlockForms, sample.as_deref())
        .expect("wishes");
    let numbers = specs.iter().map(|s| s.source).collect();
    // the scope of source n is the scope of the n-th `[[source]]` (`all` = no scope)
    let scope = |n: u32| {
        let at = n as usize - 1;
        let text = layout.doc().sources[at]
            .v
            .scope
            .as_ref()
            .map(|s| s.text().to_owned());
        text.filter(|s| s != "all" && s != "selected-list")
            .unwrap_or_default()
    };
    let all = specs
        .into_iter()
        .map(|s| {
            let w = scope(s.source);
            records_scoped(s, &w)
        })
        .collect();
    Arc::new(PerSource(all, numbers))
}
use drawn_common::Drawn;

const TEXT: &str = include_str!("fixtures/coding/coding-layout.toml");
const FILE: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/tests/fixtures/coding/coding-layout.toml"
);
/// The block `code-editor` of source 2 draws its panel under this id (the record is named by the scope of the source).
const EDITOR: &str = "code-editor-split-urn:fs-sample:single-record@1.3.0:1__panel_0";

#[test]
fn the_layout_reads_passes_the_strict_check_and_composes_with_the_tab_names_of_the_children() {
    let doc =
        read_layout(&mut TEXT.as_bytes(), Path::new("coding.toml"), Format::Toml).expect("reads");
    let found = doc.clone().check(&Blocks::rules(), &Limits::declared());
    assert!(found.is_ok(), "{:?}", found.err());
    let layout = doc
        .check(&OpenCatalog, &Limits::declared())
        .expect("checks");
    let comp = compose(&view_of(&layout, "en"), &Blocks::standard());
    assert_eq!(comp.state, HostState::Ready, "{:?}", comp.lacking);
    // split row -> (list, split column -> (editor, tabs))
    let Some(Node::Frame {
        frame, children, ..
    }) = comp.screens[0]
        .nodes
        .iter()
        .find(|n| matches!(n, Node::Frame { .. }))
    else {
        panic!("the page has a frame");
    };
    assert_eq!(frame, "split");
    let Some(Node::Frame {
        frame: inner,
        children: panes,
        ..
    }) = children.iter().find(|n| matches!(n, Node::Frame { .. }))
    else {
        panic!("the right pane is a frame");
    };
    assert_eq!(inner, "split");
    let Some(Node::Frame {
        frame: bottom,
        children: tabs,
        ..
    }) = panes.iter().find(|n| matches!(n, Node::Frame { .. }))
    else {
        panic!("the bottom pane is a frame");
    };
    assert_eq!(bottom, "tabs");
    let names: Vec<String> = tabs
        .iter()
        .filter_map(|n| match n {
            Node::Block { name, .. } => name.clone(),
            _ => None,
        })
        .collect();
    assert_eq!(names, ["runs", "workflows"]);
}

/// The box `(x, y, width, height)` of the element `#id`, which must be drawn.
fn bounds(w: &Drawn, id: &str) -> (f32, f32, f32, f32) {
    let node =
        w.ui.find(&format!("#{id}"))
            .unwrap_or_else(|| panic!("`{id}` is not drawn"));
    let b =
        w.ui.tree()
            .get_absolute_bounds(node)
            .unwrap_or_else(|| panic!("`{id}` has no box"));
    (b.x, b.y, b.width, b.height)
}

#[test]
#[cfg_attr(
    windows,
    ignore = "wgpu Validation Error on windows-2022 without a GPU adapter"
)]
fn the_sidebar_stands_left_the_editor_above_and_the_tab_names_at_the_bottom() {
    let Some(w) = Drawn::open_file(FILE, "coding", per_source) else {
        return;
    };
    let side = bounds(&w, "frame:coding/split-0-first");
    let editor_pane = bounds(&w, "frame:coding/right-0-first");
    let bottom_pane = bounds(&w, "frame:coding/right-0-second");
    let editor = bounds(&w, EDITOR);
    let row = bounds(&w, "frame-tabs");
    let runs = bounds(&w, "frame-tabs-tab-runs");
    let workflows = bounds(&w, "frame-tabs-tab-workflows");
    let panel = bounds(&w, "frame-tabs-panel-runs");

    // no pane is clipped to nothing: every region has a width and a height that can be used
    for (name, (_, _, width, height)) in [
        ("sidebar", side),
        ("editor pane", editor_pane),
        ("editor", editor),
        ("bottom pane", bottom_pane),
        ("tab row", row),
        ("tab runs", runs),
        ("tab workflows", workflows),
    ] {
        assert!(
            width > 40.0 && height > 10.0,
            "{name} is clipped: {width} x {height}"
        );
    }
    // the sidebar is left of the editor and the two do not overlap
    assert!(
        side.0 + side.2 <= editor_pane.0 + 0.5,
        "sidebar {side:?} beside editor {editor_pane:?}"
    );
    // the editor is above the tab row, with the whole editor ending before the row starts
    assert!(
        editor.1 + editor.3 <= row.1,
        "editor {editor:?} above tab row {row:?}"
    );
    assert!(
        row.1 > editor_pane.1 + editor_pane.3 - 0.5,
        "tab row below the editor pane"
    );
    // the names stand at the BOTTOM edge of their frame: below their panel, in the lower end of the bottom pane
    assert!(
        runs.1 >= panel.1 + panel.3,
        "names {runs:?} under the panel {panel:?}"
    );
    let frame_bottom = bottom_pane.1 + bottom_pane.3;
    assert!(
        runs.1 + runs.3 <= frame_bottom + 0.5,
        "the names stay inside their frame"
    );
    assert!(
        frame_bottom - (runs.1 + runs.3) < 24.0,
        "the names touch the bottom edge: {runs:?} in {bottom_pane:?}"
    );
    // both names stand in ONE row, side by side
    assert!((runs.1 - workflows.1).abs() < 1.0 && runs.0 + runs.2 <= workflows.0 + 0.5);
}
