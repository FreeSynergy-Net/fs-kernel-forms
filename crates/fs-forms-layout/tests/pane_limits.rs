//! The limits of the panes of a `split` frame (cut pane limits, rulings M1 and clamp rows): the load check names the pane and the cause.

mod support;
use fs_forms_layout::*;
use support::*;

fn attr(name: &str, value: &str) -> Item<AttrDoc> {
    bare(AttrDoc {
        name: name.into(),
        value: AttrValue::Text(value.into()),
    })
}

fn pane(name: &str, set: &[(&str, &str)]) -> Item<PlaceNode> {
    bare(PlaceNode::Block(BlockDoc {
        name: Some(name.into()),
        place: name.into(),
        block: "table".into(),
        source: None,
        title_key: None,
        text_key: None,
        set: set.iter().map(|(n, v)| attr(n, v)).collect(),
        bindings: vec![],
    }))
}

fn causes(axis: Option<&str>, first: &[(&str, &str)]) -> Vec<String> {
    let mut d = doc("board");
    d.format = 1;
    d.pages[0].elem = None;
    d.messages[0].elem = None;
    d.pages[0].v.blocks.clear();
    d.pages[0].v.places = vec![bare(PlaceNode::Frame(FrameDoc {
        name: None,
        title_key: None,
        place: "main".into(),
        frame: "split".into(),
        set: axis.map(|a| attr("axis", a)).into_iter().collect(),
        children: vec![pane("left", first), pane("right", &[])],
    }))];
    d.check(&OpenCatalog, &Limits::declared())
        .err()
        .unwrap_or_default()
        .iter()
        .filter(|c| c.code() == LayoutCode::PaneLimitInvalid)
        .map(|c| {
            assert_eq!(c.param_text("place"), Some("left"), "names the pane");
            format!(
                "{}:{}",
                c.param_text("name").unwrap(),
                c.param_text("cause").unwrap()
            )
        })
        .collect()
}

#[test]
fn good_limits_pass() {
    let ok = [
        ("min-width", "16em"),
        ("max-width", "60%"),
        ("overflow", "auto"),
    ];
    assert_eq!(causes(None, &ok), Vec::<String>::new());
    let column = [("min-height", "120px"), ("overflow", "hidden")];
    assert_eq!(causes(Some("column"), &column), Vec::<String>::new());
}

#[test]
fn unknown_overflow_and_unknown_unit_are_refused() {
    assert_eq!(
        causes(None, &[("overflow", "clip")]),
        ["overflow:overflow-unknown"]
    );
    assert_eq!(
        causes(None, &[("min-width", "3pt")]),
        ["min-width:unit-unknown"]
    );
    assert_eq!(
        causes(None, &[("max-width", "-2px")]),
        ["max-width:unit-unknown"]
    );
}

#[test]
fn a_minimum_above_the_maximum_is_refused() {
    let set = [("min-width", "30em"), ("max-width", "20em")];
    assert_eq!(causes(None, &set), ["min-width:min-above-max"]);
}

#[test]
fn a_height_limit_on_a_row_is_refused_and_not_on_a_column() {
    assert_eq!(
        causes(None, &[("min-height", "5em")]),
        ["min-height:height-on-row"]
    );
    assert_eq!(
        causes(Some("column"), &[("min-height", "5em")]),
        Vec::<String>::new()
    );
}

#[test]
fn overflow_visible_beside_a_neighbour_is_refused() {
    // M1: every pane of a split has a neighbour.
    assert_eq!(
        causes(None, &[("overflow", "visible")]),
        ["overflow:visible-beside-neighbour"]
    );
}

#[test]
fn a_refusal_never_carries_the_value_text() {
    let found = causes(None, &[("min-width", "secret-value")]);
    assert_eq!(found, ["min-width:unit-unknown"]);
}
