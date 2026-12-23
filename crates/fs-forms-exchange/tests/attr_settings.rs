//! The structured spelling `active = { setting = "program.tasks.start-view" }` in the file: read, written, round trip; a plain string
//! stays a string; any other table is an error of the file.

use std::path::Path;

use fs_forms_exchange::{Format, read_layout, write_layout};
use fs_forms_layout::{AttrValue, LayoutCode, LayoutDoc, Limits, OpenCatalog, PlaceNode};
use fs_kernel_types::coded::Coded;

const HEAD: &str = "schema = 3\nkind = \"frontend\"\nid = \"board\"\nextends = \"net.example.Tasks\"\nexec = \"fs-forms-run\"\ntitle = \"t\"\n\n[[page]]\nelem = \"page:board\"\npage = \"board\"\nframe = \"app-window\"\nnavigation = \"single\"\n\n[[page.place]]\nelem = \"frame:board/main\"\nat = \"main\"\nframe = \"tabs\"\n";
const TAIL: &str =
    "\n[[message]]\nelem = \"message:t/de\"\nkey = \"t\"\nlang = \"de\"\ntext = \"T\"\n";

fn file(set: &str) -> String {
    format!("{HEAD}{set}{TAIL}")
}

fn read(text: &str) -> Result<LayoutDoc, Vec<Coded<LayoutCode>>> {
    read_layout(&mut text.as_bytes(), Path::new("t.toml"), Format::Toml)
}

fn active(doc: &LayoutDoc) -> AttrValue {
    let PlaceNode::Frame(f) = &doc.pages[0].v.places[0].v else {
        panic!("frame")
    };
    f.set
        .iter()
        .find(|a| a.v.name == "active")
        .expect("active")
        .v
        .value
        .clone()
}

#[test]
fn a_setting_reference_is_read_written_and_read_again() {
    let text = file("set = { active = { setting = \"program.tasks.start-view\" } }\n");
    let doc = read(&text).expect("read");
    assert_eq!(
        active(&doc),
        AttrValue::Setting("program.tasks.start-view".into())
    );
    let layout = doc
        .clone()
        .check(&OpenCatalog, &Limits::declared())
        .expect("check");
    let mut out = Vec::new();
    write_layout(&layout, Format::Toml, true, &mut out).expect("write");
    let written = String::from_utf8(out).expect("utf8");
    assert!(
        written.contains("setting = \"program.tasks.start-view\""),
        "{written}"
    );
    let again = read(&written).expect("read again");
    assert_eq!(active(&again), active(&doc));
}

#[test]
fn a_plain_string_stays_text() {
    let doc = read(&file("set = { active = \"board\" }\n")).expect("read");
    assert_eq!(active(&doc), AttrValue::Text("board".into()));
}

#[test]
fn another_table_is_an_error_of_the_file() {
    for set in [
        "set = { active = { other = \"x\" } }\n",
        "set = { active = { setting = \"program.a.b\", more = \"x\" } }\n",
        "set = { active = { setting = 1 } }\n",
    ] {
        let errs = read(&file(set)).expect_err("must fail");
        assert!(
            errs.iter().all(|c| c.code() == LayoutCode::ImportInvalid) && !errs.is_empty(),
            "{set}: {errs:?}"
        );
    }
}
