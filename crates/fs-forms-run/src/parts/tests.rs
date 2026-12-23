//! Pattern: none (tests of the notice of a locked part).

use super::{notice, notice_items};
use fs_components_widgets::states::Labels;
use fs_components_words::Localized as _;

#[test]
fn the_notice_of_a_locked_part_says_how_many_of_how_many_it_could_not_show() {
    let labels = Labels::for_locale(&fs_components_words::Locale::english());
    let lines = vec!["a".to_owned(), "b".to_owned(), "c".to_owned()];
    let lead = notice(&labels, "side", &lines).lead().to_owned();
    assert_eq!(lead, labels.partial(3, 3));
    assert_ne!(
        lead,
        labels.partial(3, 99),
        "the total is the number of lines"
    );
    assert_ne!(
        lead,
        labels.partial(1, 3),
        "the failed ones are all of them"
    );
    assert_eq!(
        notice(&labels, "", &lines[..1]).lead(),
        labels.partial(1, 1)
    );
}

#[test]
fn a_notice_counts_one_per_line_and_names_the_part_in_the_first() {
    let lines = vec!["a".to_owned(), "b".to_owned()];
    assert_eq!(
        notice_items("side", &lines),
        (vec!["side: a".to_owned(), "b".to_owned()], 2)
    );
    assert_eq!(notice_items("", &lines), (lines.clone(), 2));
    assert_eq!(notice_items("x", &[]), (Vec::new(), 0));
}

use super::{Part, line, parts};
use crate::compose::Node;
use crate::view::Coded;
use crate::words::words;
use fs_components_words::Locale;

#[test]
fn a_code_without_a_sentence_is_named_in_a_sentence_never_alone() {
    let t = words(&Locale::english());
    let unknown = Coded::new("bind-error-locked").with("part", "page:board");
    assert_eq!(
        line(&t, &unknown),
        "Something went wrong here (bind-error-locked) part=page:board"
    );
    let known = Coded::new("host-error-no-pages");
    let l = line(&t, &known);
    assert!(
        l.contains("host-error-no-pages") && l.contains("The layout has no pages"),
        "{l}"
    );
}

#[test]
fn every_code_of_a_locked_part_is_a_line() {
    let t = words(&Locale::english());
    let node = Node::Locked {
        place: Some("board".into()),
        codes: vec![Coded::new("a-code"), Coded::new("b-code")],
    };
    match &parts(&t, &[node])[0] {
        Part::Locked { name, lines } => assert_eq!((name.as_str(), lines.len()), ("board", 2)),
        other => panic!("{other:?}"),
    }
}
