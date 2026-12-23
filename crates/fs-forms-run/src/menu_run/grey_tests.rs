//! The reason of a greyed line of the program menu: the command's own text first, else the text of the cause (nothing selected, no
//! right, nothing connected yet), in English and German; every cause has a text in every language.
//!
//! Pattern: none (tests). Mutants (by hand, red): `cause` that never answers `NoRight` -> `a_line_the_person_may_not_run_says_no_right`
//! fails; `cause` that checks the right before the selection -> `a_line_of_a_selection_says_select_first` fails; `reason` that skips
//! `own` -> `the_command_own_text_comes_first` fails; `own` that reads the label id without `.grey` -> the same test fails; a cause
//! id missing from a word file -> `every_cause_has_a_text_in_every_language` fails.

use std::sync::Arc;

use fs_components_app::MenuEntry;
use fs_components_words::{Args, Locale, TextId, Words as _};

use super::grey::Cause;
use super::tests::{MAKE, click, may, only};
use super::{Click, Records};
use crate::command_params::declared;
use crate::menus::program_menus;
use crate::view::{MenuItem, MenuState};
use crate::words::words;
use crate::write::fixture::{FakeWriter, data, records};

fn command_line(selection: bool) -> MenuItem {
    let mut item = MenuItem::new(MAKE, "Make", MenuState::Coming);
    item.command = Some(MAKE.to_owned());
    item.needs_record = selection;
    item
}

fn line(item: MenuItem, c: &Click, lang: &str) -> MenuEntry {
    let locale = Locale::from_posix(lang).expect("a locale");
    program_menus(&words(&locale), &only(item), Some(c))
        .into_iter()
        .flat_map(|m| m.entries)
        .next()
        .expect("one line")
}

#[test]
fn a_line_the_person_may_not_run_says_no_right() {
    let entry = line(command_line(false), &click(may(false)), "en");
    assert!(entry.disabled);
    assert_eq!(entry.reason.as_deref(), Some("You may not do this here"));
    let de = line(command_line(false), &click(may(false)), "de");
    assert_eq!(de.reason.as_deref(), Some("Das darfst du hier nicht tun"));
}

#[test]
fn a_line_of_a_selection_says_select_first() {
    // the person may not run it either, but nothing is selected: that is the first thing to fix
    for records in [may(false), may(true)] {
        let entry = line(command_line(true), &click(records), "en");
        assert_eq!(entry.reason.as_deref(), Some("Select an entry first"));
    }
    let de = line(command_line(true), &click(may(true)), "de");
    assert_eq!(de.reason.as_deref(), Some("Erst einen Eintrag wählen"));
}

#[test]
fn a_line_with_nothing_behind_it_says_so() {
    let mut item = MenuItem::new("a", "A", MenuState::Coming);
    item.command = None;
    let entry = line(item, &click(may(true)), "en");
    assert_eq!(
        entry.reason.as_deref(),
        Some("This line is described but nothing is connected to it yet.")
    );
}

#[test]
fn the_command_own_text_comes_first() {
    let records = |label: Option<&str>| -> Arc<dyn Records> {
        let mut decl = declared(MAKE, vec![]);
        decl.label = label.map(str::to_owned);
        let mut r = records(&Arc::new(FakeWriter::default()), data());
        r.declared = vec![decl];
        Arc::new(r)
    };
    let with_texts = |label: Option<&str>| {
        let mut c = click(records(label));
        let ctx = Arc::make_mut(&mut c.ctx);
        ctx.say = Arc::new(|k: &str| match k {
            "m.cmd.make.grey" => "Needs a finished draft".to_owned(),
            other => other.to_owned(),
        });
        line(command_line(false), &c, "en")
    };
    assert_eq!(
        with_texts(Some("m.cmd.make")).reason.as_deref(),
        Some("Needs a finished draft")
    );
    // no text of its own (or no label): the cause says it
    assert_eq!(
        with_texts(None).reason.as_deref(),
        Some("You may not do this here")
    );
    assert_eq!(
        with_texts(Some("m.cmd.other")).reason.as_deref(),
        Some("You may not do this here")
    );
}

#[test]
fn every_cause_has_a_text_in_every_language() {
    for lang in ["en", "de"] {
        let texts = words(&Locale::from_posix(lang).expect("a locale"));
        let said: Vec<String> = Cause::ALL
            .iter()
            .map(|c| {
                let id = TextId::new(c.text_id());
                assert!(texts.say(&id, &Args::new()).is_found(), "{lang} {id:?}");
                texts.plain(c.text_id())
            })
            .collect();
        assert!(said.iter().all(|s| !s.is_empty()), "{lang}");
        for (i, a) in said.iter().enumerate() {
            assert!(said[i + 1..].iter().all(|b| a != b), "{lang}: twin texts");
        }
    }
}
