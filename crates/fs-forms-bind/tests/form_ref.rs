//! N1: a form name that would blur the id of a window (`/`, `@`, whitespace, a control character, nothing) never becomes a `FormRef`.

use fs_forms_bind::{FORM_REF_INVALID, FormRef};

fn form(name: &str) -> FormRef {
    FormRef {
        name: name.into(),
        major: 1,
        minor: 0,
    }
}

#[test]
fn a_plain_name_with_a_version_is_read() {
    let me = FormRef::parse("me@1.0.0").unwrap();
    assert_eq!((me.name.as_str(), me.major, me.minor), ("me", 1, 0));
    assert_eq!(FormRef::parse("single-record@1.3").unwrap().minor, 3);
}

#[test]
fn a_name_that_blurs_a_window_id_is_refused_with_the_existing_code_style() {
    for bad in ["a/b", "a b", "a\tb", "a\nb", "a\u{7}b", "", "x@y"] {
        let why = form(bad).checked().unwrap_err();
        assert_eq!(why.code, FORM_REF_INVALID, "{bad:?}");
        assert_eq!(why.param("form"), Some(bad));
    }
    assert!(FormRef::parse("a/b@1.0").is_err());
    assert!(FormRef::parse("a b@1.0").is_err());
}

#[test]
fn a_text_without_a_version_or_with_a_bad_one_is_refused() {
    for bad in ["me", "me@", "me@1", "me@a.b", "me@1.0.x"] {
        assert_eq!(
            FormRef::parse(bad).unwrap_err().code,
            FORM_REF_INVALID,
            "{bad}"
        );
    }
}
