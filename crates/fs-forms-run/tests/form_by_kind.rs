//! `[form-by-kind."<command>"]` in a description: read from a fill, checked against the commands the description runs, written and
//! read back unchanged, and handed to the host as rows the window looks up by command and kind.
//!
//! Pattern: none (tests).

#[path = "../../fs-forms-layout/tests/support/param_text.rs"]
mod param_text;
use param_text::ParamText as _;

use std::path::Path;

use fs_forms_exchange::{Format, read_layout, write_layout};
use fs_forms_layout::{Layout, LayoutCode, Limits};
use fs_forms_run::Blocks;
use fs_kernel_types::coded::Coded;

const MANAGER: &str = include_str!("fixtures/templates/manager.fill.toml");

fn with_rows(rows: &str) -> String {
    format!("{MANAGER}\n[form-by-kind.\"person.profile.update\"]\n{rows}")
}

fn checked(text: &str) -> Result<Layout, Vec<Coded<LayoutCode>>> {
    read_layout(&mut text.as_bytes(), Path::new("t.fill.toml"), Format::Toml)
        .unwrap_or_else(|e| panic!("read: {e:?}"))
        .check(&Blocks::rules(), &Limits::declared())
}

#[test]
fn a_row_of_the_fill_reaches_the_description() {
    let layout = checked(&with_rows("\"core.ai\" = \"ai-settings@1.0\"\n")).expect("checks");
    let rows = &layout.doc().form_by_kind;
    assert_eq!(rows.len(), 1);
    assert_eq!(
        (
            rows[0].command.as_str(),
            rows[0].mark.as_str(),
            rows[0].form.as_str()
        ),
        ("person.profile.update", "core.ai", "ai-settings@1.0")
    );
}

#[test]
fn the_rows_are_written_and_read_back_unchanged() {
    let layout = checked(&with_rows("\"core.ai\" = \"ai-settings@1.0\"\n")).expect("checks");
    let mut out = Vec::new();
    write_layout(&layout, Format::Toml, false, &mut out).expect("write");
    let text = String::from_utf8(out).expect("utf8");
    assert!(text.contains("form-by-kind"), "{text}");
    let again = read_layout(&mut text.as_bytes(), Path::new("t.toml"), Format::Toml)
        .expect("read back")
        .check(&Blocks::rules(), &Limits::declared())
        .expect("checks again");
    assert_eq!(again.doc().form_by_kind, layout.doc().form_by_kind);
}

fn causes(result: Result<Layout, Vec<Coded<LayoutCode>>>) -> Vec<String> {
    result
        .err()
        .unwrap_or_default()
        .iter()
        .filter(|c| c.code() == LayoutCode::FormByKindInvalid)
        .filter_map(|c| c.param_text("cause").map(str::to_owned))
        .collect()
}

#[test]
fn a_row_for_a_command_nobody_runs_or_with_a_bad_form_is_refused() {
    let unknown =
        MANAGER.to_owned() + "\n[form-by-kind.\"person.nobody\"]\n\"core.ai\" = \"x@1.0\"\n";
    assert_eq!(causes(checked(&unknown)), ["command-unknown"]);
    assert_eq!(
        causes(checked(&with_rows(
            "\"core.ai\" = \"person.ai.settings\"\n"
        ))),
        ["form-invalid"]
    );
}
