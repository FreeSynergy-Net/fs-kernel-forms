//! A fill that names several templates in `uses = [..]`: the templates are joined in order, a word both declare has ONE value, the
//! source numbers of the later template move behind the sources of the earlier one, and an element both use is refused.
//!
//! Pattern: none (tests).
#[path = "../../fs-forms-layout/tests/support/param_text.rs"]
mod param_text;
use param_text::ParamText as _;

use std::path::Path;

use fs_forms_exchange::{Format, read_layout_with, read_template};
use fs_forms_layout::{ActionTarget, LayoutCode, LayoutDoc, PlaceNode, TemplateRegistry};
use fs_kernel_types::coded::Coded;

/// A test template with one source, one menu line on it, one page with a block on it and the words `title`, `contract`, `type`.
fn template(id: &str, menu_elem: &str, extra: &str) -> String {
    let title = if extra.is_empty() {
        ""
    } else {
        "\ntitle = \"{extra}\""
    };
    format!(
        r#"schema = 4
kind = "template"
id = "{id}"
version = "1.0.0"
exec = "fs-forms-run"
title = "{{title}}"

[[param]]
name = "title"
doc = "title key"
[[param]]
name = "contract"
doc = "contract range"
[[param]]
name = "type"
doc = "record type"
{extra}
[[source]]
elem = "source:{id}"
n = 1
contract = "{{contract}}"
type = "{{type}}"

[[menu]]
elem = "{menu_elem}"
kind = "command"
source = 1
command = "{id}.add"

[[page]]
elem = "page:{id}"
page = "{id}"
frame = "workbench"
navigation = "single"

[[page.place]]
elem = "block:{id}"
at = "main"
block = "grid"
source = 1{title}

[[action]]
elem = "action:{id}"
trigger = "button"
source = 1
command = "{id}.add"
"#
    )
}

const MORE: &str = "[[param]]\nname = \"extra\"\ndoc = \"only the second declares it\"\n";

fn registry(second_menu: &str) -> TemplateRegistry {
    let read = |text: &str| {
        read_template(&mut text.as_bytes(), Path::new("t.toml"), Format::Toml).expect("template")
    };
    TemplateRegistry::new(vec![
        read(&template("alpha", "menu:alpha", "")),
        read(&template("beta", second_menu, MORE)),
    ])
}

fn fill(uses: &str, extra: &str) -> String {
    format!(
        "schema = 4\nkind = \"fill\"\nuses = {uses}\nid = \"both\"\nextends = \"net.example.Both\"\n\n[param]\ntitle = \"both-title\"\ncontract = \"tasks@>=0.2, <0.3\"\ntype = \"Task\"\n{extra}"
    )
}

const BOTH: &str = "[\"alpha@>=1.0, <2.0\", \"beta@>=1.0, <2.0\"]";

fn read(text: &str, second_menu: &str) -> Result<LayoutDoc, Vec<Coded<LayoutCode>>> {
    read_layout_with(
        &mut text.as_bytes(),
        Path::new("both.fill.toml"),
        Format::Toml,
        &registry(second_menu),
    )
}

#[test]
fn the_templates_are_joined_in_order_with_one_value_per_word() {
    let doc = read(&fill(BOTH, "extra = \"x\"\n"), "menu:beta").expect("expand");
    assert_eq!(doc.key.frontend, "both");
    let ranges: Vec<&str> = doc.sources.iter().map(|s| s.v.range.as_str()).collect();
    assert_eq!(ranges, ["tasks@>=0.2, <0.3", "tasks@>=0.2, <0.3"]);
    let commands: Vec<_> = doc.menu.iter().map(|m| m.v.command.clone()).collect();
    assert_eq!(
        commands,
        [
            Some((1, "alpha.add".to_owned())),
            Some((2, "beta.add".to_owned()))
        ],
        "the source numbers of the second template move behind the first"
    );
    let blocks: Vec<Option<u32>> = doc
        .pages
        .iter()
        .flat_map(|p| p.v.places.iter())
        .filter_map(|n| match &n.v {
            PlaceNode::Block(b) => Some(b.source),
            _ => None,
        })
        .collect();
    assert_eq!(blocks, [Some(1), Some(2)]);
    let targets: Vec<&ActionTarget> = doc.actions.iter().map(|a| &a.v.target).collect();
    assert!(matches!(
        targets[1],
        ActionTarget::Command { source: 2, .. }
    ));
    assert_eq!(doc.pages.len(), 2);
}

#[test]
fn a_word_of_the_second_template_needs_its_value_too() {
    let missing = read(&fill(BOTH, ""), "menu:beta").expect_err("no value");
    assert_eq!(missing[0].code(), LayoutCode::FillParamMissing);
    assert_eq!(missing[0].param_text("param"), Some("extra"));
    let stray = read(&fill(BOTH, "extra = \"x\"\nnothing = \"x\"\n"), "menu:beta")
        .expect_err("unknown word");
    assert_eq!(stray[0].code(), LayoutCode::FillParamUnknown);
}

#[test]
fn the_same_element_in_both_templates_is_refused() {
    let problems = read(&fill(BOTH, ""), "menu:alpha").expect_err("twice");
    assert_eq!(problems.len(), 1);
    assert_eq!(problems[0].code(), LayoutCode::FillElementTwice);
    assert_eq!(problems[0].param_text("elem"), Some("menu:alpha"));
    assert_eq!(problems[0].param_text("template"), Some("beta"));
    assert_eq!(
        problems[0].param_text("line"),
        Some("3"),
        "the line of `uses`"
    );
}

#[test]
fn an_unknown_second_template_is_named() {
    let problems = read(
        &fill("[\"alpha@>=1.0, <2.0\", \"gamma@>=1.0, <2.0\"]", ""),
        "menu:beta",
    )
    .expect_err("unknown");
    assert_eq!(problems[0].code(), LayoutCode::FillTemplateUnknown);
    assert_eq!(problems[0].param_text("template"), Some("gamma"));
}

#[test]
fn a_single_name_stays_valid_and_an_empty_list_is_refused() {
    let one = read(&fill("\"alpha@>=1.0, <2.0\"", ""), "menu:beta").expect("one template");
    assert_eq!(one.sources.len(), 1);
    let none = read(&fill("[]", ""), "menu:beta").expect_err("empty");
    assert_eq!(none[0].code(), LayoutCode::ImportInvalid);
}
