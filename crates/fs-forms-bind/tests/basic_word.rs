//! The words of the basic types: each kind object says its own word and parses it back; no second word table anywhere.
//!
//! Pattern: Value object round trip (kit row for `Basic::word` / `Basic::from_word`).

use fs_forms_bind::Basic;

#[test]
fn every_basic_round_trips_through_its_word() {
    for basic in Basic::ALL {
        let word = basic.word().expect("a known basic has a word");
        assert_eq!(Basic::from_word(word), basic, "`{word}`");
    }
}

#[test]
fn the_words_are_distinct() {
    let mut words: Vec<_> = Basic::ALL.iter().filter_map(|b| b.word()).collect();
    words.sort_unstable();
    words.dedup();
    assert_eq!(words.len(), Basic::ALL.len());
}

#[test]
fn unknown_has_no_word_and_an_unknown_word_is_unknown() {
    assert_eq!(Basic::Unknown.word(), None);
    assert_eq!(Basic::from_word("Hologram"), Basic::Unknown);
    assert_eq!(
        Basic::from_word("text"),
        Basic::Unknown,
        "the catalog words are exact (the schema names are another thing)"
    );
    assert_eq!(Basic::from_word(""), Basic::Unknown);
}

#[test]
fn the_list_holds_every_variant_but_unknown() {
    // an exhaustive match: a new variant fails to compile here until it is listed in ALL and given a word
    for basic in Basic::ALL {
        match basic {
            Basic::Text
            | Basic::Email
            | Basic::Phone
            | Basic::Number
            | Basic::Bool
            | Basic::Date
            | Basic::DateTime
            | Basic::Choice
            | Basic::Reference
            | Basic::Keywords
            | Basic::Link
            | Basic::Image
            | Basic::MultilineText
            | Basic::Whole
            | Basic::Duration
            | Basic::Measure => {}
            Basic::Unknown => panic!("Unknown is not in ALL"),
        }
    }
}

#[test]
fn the_four_sheet_words_are_carried() {
    for (basic, word, name) in [
        (Basic::MultilineText, "MultilineText", "multilineText"),
        (Basic::Whole, "Whole", "whole"),
        (Basic::Duration, "Duration", "duration"),
        (Basic::Measure, "Measure", "measure"),
    ] {
        assert!(Basic::ALL.contains(&basic), "{word} is in ALL");
        assert_eq!(basic.word(), Some(word));
        assert_eq!(Basic::from_word(word), basic);
        assert_eq!(basic.name(), name, "the schema name is the sheet word");
        assert!(!basic.has_schemes());
    }
    assert_eq!(Basic::from_word("multilineText"), Basic::Unknown);
}
