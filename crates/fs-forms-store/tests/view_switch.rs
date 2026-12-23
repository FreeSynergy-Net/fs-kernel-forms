//! A layout with a view switch (a `tabs` frame whose children carry a `name` and a `title` key, and whose `active` is a setting
//! reference) goes to rows and back unchanged; the red sides: rows without the child name, the title or the setting kind do not give
//! the same layout back.
//!
//! Pattern: none (tests). Mutants (by hand, red): `node_rows` that drops `child_name` -> `the_name_and_title_of_a_child_survive_the_rows`
//! fails; one that drops the frame's `title_key` -> the same test fails; `attr_rows` that writes every value as `text` ->
//! `a_setting_reference_survives_the_rows` fails; `attrs` that reads every value as text -> the same test fails.
use fs_forms_layout::*;
use fs_forms_store::*;

#[path = "tree/cases.rs"]
#[allow(dead_code)]
mod cases;
use cases::*;

fn switch() -> Layout {
    let mut board = block("board", "main", "field-card", &[]);
    let mut list = frame("list", "main", "stack", &[], vec![]);
    if let PlaceNode::Block(b) = &mut board.v {
        b.name = Some("board".into());
        b.title_key = Some("view-board".into());
    }
    if let PlaceNode::Frame(f) = &mut list.v {
        f.name = Some("list".into());
        f.title_key = Some("view-list".into());
    }
    let mut tabs = frame("views", "main", "tabs", &[], vec![board, list]);
    if let PlaceNode::Frame(f) = &mut tabs.v {
        f.set.push(it(
            "attr:views/active",
            AttrDoc {
                name: "active".into(),
                value: AttrValue::Setting("program.tasks.start-view".into()),
            },
        ));
        f.set.push(it(
            "attr:views/position",
            AttrDoc {
                name: "position".into(),
                value: AttrValue::Text("top".into()),
            },
        ));
    }
    layout(vec![tabs], vec![])
}

fn column(table: &str, name: &str) -> usize {
    ALL.iter()
        .find(|t| t.name == table)
        .and_then(|t| t.cols.iter().position(|c| c.name == name))
        .unwrap_or_else(|| panic!("{table}.{name}"))
}

#[test]
fn a_layout_with_a_view_switch_survives_the_rows() {
    let l = switch();
    let rows = to_rows(&l, &meta()).expect("rows");
    assert_eq!(validate(&rows), Vec::<String>::new());
    let back = from_rows(&rows, &meta().id).expect("back");
    assert_eq!(back, l);
    assert_eq!(back.digest(), l.digest());
}

#[test]
fn the_name_and_title_of_a_child_survive_the_rows() {
    let rows = to_rows(&switch(), &meta()).expect("rows");
    let back = from_rows(&rows, &meta().id).expect("back");
    let PlaceNode::Frame(tabs) = &back.doc().pages[0].v.places[0].v else {
        panic!("a frame")
    };
    let names: Vec<_> = tabs
        .children
        .iter()
        .map(|c| match &c.v {
            PlaceNode::Block(b) => (b.name.clone(), b.title_key.clone()),
            PlaceNode::Frame(f) => (f.name.clone(), f.title_key.clone()),
            _ => panic!("a block or a frame"),
        })
        .collect();
    assert_eq!(
        names,
        vec![
            (Some("board".to_owned()), Some("view-board".to_owned())),
            (Some("list".to_owned()), Some("view-list".to_owned())),
        ]
    );
    // the red side: rows that lost the names are another layout
    for lost in ["child_name", "title_key"] {
        let mut broken = rows.clone();
        let c = column("forms_node", lost);
        for r in broken.tables.get_mut("forms_node").unwrap() {
            r[c] = Cell::Null;
        }
        let other = from_rows(&broken, &meta().id).expect("rows still read");
        assert_ne!(other, switch(), "{lost}");
    }
}

#[test]
fn a_setting_reference_survives_the_rows() {
    let rows = to_rows(&switch(), &meta()).expect("rows");
    let back = from_rows(&rows, &meta().id).expect("back");
    let PlaceNode::Frame(tabs) = &back.doc().pages[0].v.places[0].v else {
        panic!("a frame")
    };
    let active = tabs
        .set
        .iter()
        .find(|a| a.v.name == "active")
        .expect("active");
    assert_eq!(
        active.v.value.as_setting(),
        Some("program.tasks.start-view")
    );
    let position = tabs
        .set
        .iter()
        .find(|a| a.v.name == "position")
        .expect("position");
    assert_eq!(position.v.value.as_text(), Some("top"));
    // the red side: the same row read as a text is another layout
    let mut broken = rows.clone();
    let c = column("forms_attr", "value_kind");
    for r in broken.tables.get_mut("forms_attr").unwrap() {
        r[c] = Cell::Text("text".into());
    }
    assert_ne!(from_rows(&broken, &meta().id).expect("read"), switch());
}
