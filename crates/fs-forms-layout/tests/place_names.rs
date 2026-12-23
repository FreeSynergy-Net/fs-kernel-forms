//! The `name` and the title key of a child place of a frame: unique, not empty, a title needs a name.

mod support;
use fs_forms_layout::*;
use fs_kernel_types::coded::Coded;
use support::*;

fn child(name: Option<&str>, title: Option<&str>) -> Item<PlaceNode> {
    bare(PlaceNode::Block(BlockDoc {
        name: name.map(str::to_owned),
        place: "tab".into(),
        block: "board".into(),
        source: None,
        title_key: title.map(str::to_owned),
        text_key: None,
        set: vec![],
        bindings: vec![],
    }))
}

fn tabs(kids: Vec<Item<PlaceNode>>) -> LayoutDoc {
    let mut d = doc("board");
    d.format = 1;
    d.pages[0].elem = None;
    d.messages[0].elem = None;
    d.pages[0].v.blocks.clear();
    d.pages[0].v.places = vec![bare(PlaceNode::Frame(FrameDoc {
        name: None,
        title_key: None,
        place: "main".into(),
        frame: "tabs".into(),
        set: vec![],
        children: kids,
    }))];
    d
}

fn codes(kids: Vec<Item<PlaceNode>>) -> Vec<LayoutCode> {
    tabs(kids)
        .check(&OpenCatalog, &Limits::declared())
        .err()
        .unwrap_or_default()
        .iter()
        .map(Coded::code)
        .collect()
}

#[test]
fn named_children_with_titles_pass() {
    let kids = vec![
        child(Some("board"), Some("view-board")),
        child(Some("checklist"), Some("view-checklist")),
    ];
    assert_eq!(codes(kids), []);
}

#[test]
fn two_children_with_one_name_are_refused() {
    let kids = vec![child(Some("board"), None), child(Some("board"), None)];
    assert_eq!(codes(kids), [LayoutCode::PlaceNameTwice]);
}

#[test]
fn an_empty_name_is_refused() {
    assert_eq!(
        codes(vec![child(Some(""), None)]),
        [LayoutCode::PlaceNameInvalid]
    );
}

#[test]
fn a_title_without_a_name_stays_valid() {
    assert_eq!(codes(vec![child(None, Some("t")), child(None, None)]), []);
}
