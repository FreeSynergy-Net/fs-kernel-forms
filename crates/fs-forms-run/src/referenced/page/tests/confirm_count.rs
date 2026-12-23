//! The count under the head of the confirm step: when more names than the step shows at once scroll, it says how many names the yes
//! covers (English and German, plural-aware); with four or fewer names nothing is added.
//!
//! Pattern: none (tests). Mutants (by hand, red): a limit of `>=` instead of `>` -> `four_names_need_no_count` fails; a count that
//! is the number of actions instead of names -> `more_names_than_in_sight_say_how_many_the_yes_covers` fails; a text without the
//! plural rule -> `the_count_is_plural_aware` fails.

use super::*;

fn companions(count: usize) -> Companions {
    Companions::new((0..count).map(|n| {
        let name = format!("fs-package-{n}");
        Companion::new(RecordId::parse(&name).expect("an id"), line(&name))
    }))
}

fn german() -> ReferencedPage {
    mounted_in(
        Arc::new(Fake::default()),
        Locale::from_posix("de").expect("a locale"),
    )
}

#[test]
fn more_names_than_in_sight_say_how_many_the_yes_covers() {
    let page = mounted(Arc::new(Fake::default()));
    assert_eq!(
        page.of.count_line(&companions(7), 4).as_deref(),
        Some("Yes covers 7 names")
    );
    assert_eq!(
        german().of.count_line(&companions(7), 4).as_deref(),
        Some("Ja gilt für 7 Namen")
    );
}

#[test]
fn four_names_need_no_count() {
    let page = mounted(Arc::new(Fake::default()));
    for count in 0..=4 {
        assert_eq!(page.of.count_line(&companions(count), 4), None, "{count}");
    }
}

#[test]
fn the_count_is_plural_aware() {
    let page = mounted(Arc::new(Fake::default()));
    // one name over the limit of zero: the singular
    assert_eq!(
        page.of.count_line(&companions(1), 0).as_deref(),
        Some("Yes covers 1 name")
    );
    assert_eq!(
        german().of.count_line(&companions(1), 0).as_deref(),
        Some("Ja gilt für 1 Name")
    );
}
