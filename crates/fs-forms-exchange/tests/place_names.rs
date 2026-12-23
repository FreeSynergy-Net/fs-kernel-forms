//! The `name` and `title` of a child place round-trip through the file.

use std::path::Path;

use fs_forms_exchange::{Format, read_layout, write_layout};
use fs_forms_layout::{Layout, Limits, OpenCatalog};

const FILE: &str = r#"schema = 3
kind = "frontend"
id = "board"
extends = "net.example.Tasks"
exec = "fs-forms-run"
title = "t"

[[page]]
elem = "page:board"
page = "board"
frame = "app-window"
navigation = "single"

[[page.place]]
elem = "frame:board/main"
at = "main"
frame = "tabs"

[[page.place.place]]
elem = "block:board/main/one"
at = "tab"
name = "board"
title = "view-board"
block = "board"

[[page.place.place]]
elem = "block:board/main/two"
at = "tab"
name = "checklist"
title = "view-checklist"
block = "board"

[[message]]
elem = "message:t/de"
key = "t"
lang = "de"
text = "T"
"#;

fn layout(text: &str, format: Format) -> Layout {
    read_layout(&mut text.as_bytes(), Path::new("t.toml"), format)
        .expect("read")
        .check(&OpenCatalog, &Limits::declared())
        .expect("check")
}

fn export(l: &Layout, format: Format) -> String {
    let mut out = Vec::new();
    write_layout(l, format, true, &mut out).expect("write");
    String::from_utf8(out).expect("utf8")
}

#[test]
fn name_and_title_of_a_child_round_trip() {
    let first = layout(FILE, Format::Toml);
    let text = export(&first, Format::Toml);
    assert!(text.contains("view-checklist"), "{text}");
    let again = layout(&text, Format::Toml);
    assert_eq!(first.doc().pages, again.doc().pages);
}
