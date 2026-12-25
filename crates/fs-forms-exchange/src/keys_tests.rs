//! The test of `keys`: the writer emits only keys that a node description lists.
//!
//! Pattern: none (tests).

use std::path::Path;

use fs_forms_layout::{Limits, OpenCatalog};

use crate::keys::{action, bind, doc, menu, message, page, place, requires, source, view};
use crate::tree::Tree;
use crate::{Format, read_layout};

/// One description that uses every node and every optional key the writer knows.
const FILE: &str = r#"schema = 4
kind = "frontend"
id = "board"
extends = "net.example.Tasks"
exec = "fs-forms-run"
title = "board-title"
style = "default"

[[requires]]
elem = "requires:1"
contract = "tasks@>=0.2, <0.3"

[[source]]
elem = "source:1"
n = 1
contract = "tasks@>=0.2, <0.3"
type = "Task"
scope = "all"

[[menu]]
elem = "menu:1"
kind = "menu"
label = "menu-task"

[[menu.entries]]
elem = "menu:1.0"
kind = "command"
source = 1
command = "create"
on = "selected"
key = "ctrl+n"

[[page]]
elem = "page:board"
page = "board"
frame = "workbench"
navigation = "list-detail"

[[page.place]]
elem = "frame:board/split"
at = "main"
frame = "split"
name = "split"
title = "board-title"
set = { axis = "row" }

[[page.place.place]]
elem = "block:board/main"
at = "pane"
block = "board"
source = 1
name = "main"
title = "board-title"
text = "board-title"

[[page.place.place.bind]]
elem = "binding:board/main/value/0"
slot = "value"
nth = 0
field = "homepage"
role = "input"

[[page.place.place.bind.schemes]]
elem = "scheme:a"
scheme = "ssh"

[[page.place]]
elem = "settings-embed"
at = "panel"
frontend = { extends = "net.freesynergy.Settings", frontend = "settings" }
mode = "panel"
shown = "start"
scope-from = "settings-embed2"
user = ["window"]

[[page.place]]
elem = "settings-embed2"
at = "dock"
frontend = { extends = "a.B", frontend = "c" }

[[action]]
elem = "action:1"
at = "block:board/main"
trigger = "activate"
source = 1
command = "create"
confirm = "confirm"

[[view]]
elem = "view:1"
view = "all"
block = "board"
grouping = "assignee"
search = "text"
owner = "https://example.org/people/test"

[[view.order]]
elem = "order:1"
by = "field"
name = "due"
descending = true

[[message]]
elem = "message:board-title/de"
key = "board-title"
lang = "de"
text = "Aufgaben"
"#;

fn keys_of(t: &Tree) -> Vec<&str> {
    match t {
        Tree::Obj(o, _) => o.iter().map(|(k, _)| k.as_str()).collect(),
        _ => Vec::new(),
    }
}

fn get<'a>(t: &'a Tree, key: &str) -> &'a [Tree] {
    match t {
        Tree::Obj(o, _) => match o.iter().find(|(k, _)| k == key) {
            Some((_, Tree::Arr(a))) => a,
            _ => &[],
        },
        _ => &[],
    }
}

/// Every key of `node` must be in the list of its kind; returns how many tables were looked at.
fn only(node: &Tree, all: &[&str], what: &str) -> usize {
    for k in keys_of(node) {
        assert!(
            all.contains(&k),
            "{what}: the writer emits `{k}`, which no node description lists"
        );
    }
    1
}

#[test]
fn the_writer_emits_only_keys_of_the_node_descriptions() {
    let layout = read_layout(&mut FILE.as_bytes(), Path::new("t.toml"), Format::Toml)
        .expect("read")
        .check(&OpenCatalog, &Limits::declared())
        .expect("check");
    let tree = crate::write::layout_tree(&layout, true).expect("tree");
    let mut seen = only(&tree, doc::ALL, "document");
    for (key, all) in [
        (doc::REQUIRES, requires::ALL),
        (doc::SOURCE, source::ALL),
        (doc::MENU, menu::ALL),
        (doc::PAGE, page::ALL),
        (doc::ACTION, action::ALL),
        (doc::VIEW, view::ALL),
        (doc::MESSAGE, message::ALL),
    ] {
        for n in get(&tree, key) {
            seen += only(n, all, key);
        }
    }
    for n in get(&tree, doc::MENU)
        .iter()
        .flat_map(|m| get(m, menu::ENTRIES))
    {
        seen += only(n, menu::ALL, "menu entry");
    }
    for n in get(&tree, doc::VIEW)
        .iter()
        .flat_map(|v| get(v, view::ORDER))
    {
        seen += only(n, view::order::ALL, "order");
    }
    let places = get(&tree, doc::PAGE)
        .iter()
        .flat_map(|p| get(p, page::PLACE));
    let mut all_places = Vec::new();
    for p in places {
        all_places.push(p);
        all_places.extend(get(p, place::PLACE));
    }
    assert!(
        all_places.len() >= 3,
        "frame, block and frontend node were written"
    );
    for p in all_places {
        seen += only(p, place::ALL, "place");
        for b in get(p, place::BIND) {
            seen += only(b, bind::ALL, "bind");
        }
    }
    assert!(seen >= 14, "the fixture reaches every node kind: {seen}");
}
