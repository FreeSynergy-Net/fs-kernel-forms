//! `FieldShown` is open for new variants: a caller outside the crate must keep a wildcard arm, so adding a variant is not breaking.
//!
//! Pattern: none (tests).

// Outside the crate the wildcard arm is required only while the enum is `non_exhaustive`; on a closed enum it is unreachable.
#![deny(unreachable_patterns)]

use fs_forms_bind::FieldShown;

#[test]
fn a_caller_outside_the_crate_needs_a_wildcard_arm() {
    let shown = FieldShown::Empty;
    let has_text = match shown {
        FieldShown::Value(_) | FieldShown::Values(_) => true,
        FieldShown::Empty => false,
        FieldShown::Hidden { .. } => unreachable!("an empty field is not hidden"),
        _ => unreachable!("no other variant exists yet"),
    };
    assert!(!has_text);
}
