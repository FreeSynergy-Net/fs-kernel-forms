//! A setting reference as the value of an attribute: only the `active` of a frame takes one, and its key has the form of a setting key.

mod support;
use fs_forms_layout::*;
use fs_kernel_types::coded::Coded;
use support::*;

fn attr(name: &str, value: AttrValue) -> Item<AttrDoc> {
    bare(AttrDoc {
        name: name.into(),
        value,
    })
}

fn setting(key: &str) -> AttrValue {
    AttrValue::Setting(key.into())
}

fn block(set: Vec<Item<AttrDoc>>) -> Item<PlaceNode> {
    bare(PlaceNode::Block(BlockDoc {
        name: Some("board".into()),
        place: "tab".into(),
        block: "board".into(),
        source: None,
        title_key: None,
        text_key: None,
        set,
        bindings: vec![],
    }))
}

fn codes(
    frame_set: Vec<Item<AttrDoc>>,
    block_set: Vec<Item<AttrDoc>>,
) -> Vec<(LayoutCode, String)> {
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
        set: frame_set,
        children: vec![block(block_set)],
    }))];
    d.check(&OpenCatalog, &Limits::declared())
        .err()
        .unwrap_or_default()
        .iter()
        .map(|c: &Coded<LayoutCode>| {
            let cause = c.param_text("cause").unwrap_or_default().to_owned();
            (c.code(), cause)
        })
        .collect()
}

#[test]
fn active_of_a_frame_takes_a_setting_key() {
    let set = vec![attr("active", setting("program.tasks.start-view"))];
    assert_eq!(codes(set, vec![]), []);
}

#[test]
fn a_setting_on_another_attribute_of_the_frame_is_refused() {
    let set = vec![attr("position", setting("program.tasks.start-view"))];
    assert_eq!(
        codes(set, vec![]),
        [(LayoutCode::AttrSettingInvalid, "not-here".to_owned())]
    );
}

#[test]
fn a_setting_on_a_block_is_refused() {
    let set = vec![attr("active", setting("program.tasks.start-view"))];
    assert_eq!(
        codes(vec![], set),
        [(LayoutCode::AttrSettingInvalid, "not-here".to_owned())]
    );
}

#[test]
fn a_key_without_the_form_of_a_setting_key_is_refused() {
    for key in [
        "",
        "start-view",
        "program.tasks",
        "Program.tasks.x",
        "program..x",
        "program.tasks.-x",
    ] {
        let set = vec![attr("active", setting(key))];
        assert_eq!(
            codes(set, vec![]),
            [(LayoutCode::AttrSettingInvalid, "key-invalid".to_owned())],
            "{key:?}"
        );
    }
}

#[test]
fn a_plain_text_for_active_stays_valid_and_as_text_tells_the_two_apart() {
    assert_eq!(codes(vec![attr("active", "board".into())], vec![]), []);
    assert_eq!(AttrValue::from("board").as_text(), Some("board"));
    assert_eq!(setting("program.a.b").as_text(), None);
    assert_eq!(setting("program.a.b").as_setting(), Some("program.a.b"));
}
