//! The rows of `[form-by-kind]`: parsed once, a bad row is a notice, the lookup is by command and kind.
//!
//! Pattern: none (tests).

use std::fmt::Write as _;
use std::path::Path;

use fs_forms_exchange::{Format, read_layout};
use fs_forms_layout::{Layout, Limits};
use fs_interfaces::forms::MarkKey;
use fs_types::CheckedName as _;

use super::KindForms;
use crate::Blocks;

const MANAGER: &str = include_str!("../../tests/fixtures/templates/manager.fill.toml");

/// The test manager fill with the rows `(mark, form)` of `[form-by-kind."person.profile.update"]`.
fn layout(rows: &[(&str, &str)]) -> Layout {
    let mut text = MANAGER.to_owned();
    text.push_str("\n[form-by-kind.\"person.profile.update\"]\n");
    for (mark, form) in rows {
        writeln!(text, "\"{mark}\" = \"{form}\"").unwrap();
    }
    read_layout(&mut text.as_bytes(), Path::new("t.fill.toml"), Format::Toml)
        .unwrap_or_else(|e| panic!("read: {e:?}"))
        .check(&Blocks::rules(), &Limits::declared())
        .unwrap_or_else(|e| panic!("check: {e:?}"))
}

#[test]
fn a_row_is_found_by_command_and_kind_only() {
    let mut notices = Vec::new();
    let kinds = KindForms::of(
        &layout(&[("core.ai", "person.ai.settings@1.0")]),
        &mut notices,
    );
    assert_eq!(notices, []);
    let form = kinds
        .form_for("person.profile.update", &MarkKey::ai())
        .unwrap();
    assert_eq!(
        (form.name.as_str(), form.major, form.minor),
        ("person.ai.settings", 1, 0)
    );
    assert!(
        kinds
            .form_for("person.profile.delete", &MarkKey::ai())
            .is_none()
    );
    assert!(
        kinds
            .form_for(
                "person.profile.update",
                &MarkKey::parse("core.bot").unwrap()
            )
            .is_none()
    );
    assert!(kinds.names("person.profile.update") && !kinds.names("person.profile.delete"));
}

#[test]
fn a_row_that_does_not_parse_is_a_notice_and_left_out() {
    let mut notices = Vec::new();
    let kinds = KindForms::of(&layout(&[("Core AI", "x@1.0")]), &mut notices);
    assert!(kinds.is_empty());
    assert_eq!(notices.len(), 1);
    assert_eq!(notices[0].code, "form-by-kind-row-invalid");
}
