//! The title and the labels of a module form (a word id of the module, `person.cmd.me-create`) are said through the words of the
//! module that serves the form, after the words of the host and before the id itself.
//!
//! Pattern: Specification (the chain host, module, key).

mod module_form_common;

use std::sync::Arc;

use fs_components_mf2::{Mf2Texts, Source};
use fs_components_words::{Locale, Words};
use fs_forms_run::{FakeWindows, FormRecords, ModuleWords, TestCatalog, WindowOwner};
use module_form_common::{Calls, Heard, me, me_create_real as me_create, module, request};

const MODULE: &[Source] = &[Source {
    language: "en",
    text: "person.cmd.me-create = This is you\n",
}];

#[derive(Debug)]
struct Brings;

impl ModuleWords for Brings {
    fn in_locale(&self, locale: &Locale) -> Arc<dyn Words> {
        Arc::new(Mf2Texts::new(MODULE, locale))
    }
}

fn host() -> Mf2Texts {
    Mf2Texts::new(&[], &Locale::english())
}

fn session_of(words: Option<Arc<dyn ModuleWords>>) -> Arc<fs_forms_run::ModuleFormSession> {
    let (writer, heard) = (Arc::new(Calls::default()), Arc::new(Heard::default()));
    let served = module(me(), me_create(), Vec::new(), &writer);
    let records = FormRecords {
        module_words: words,
        ..(*served).clone()
    };
    let fake = FakeWindows::new(TestCatalog::default()).serving(Arc::new(records));
    let opened = fake.open_module_form(request(me().form, &heard)).unwrap();
    fake.module_form(opened.id()).unwrap()
}

#[test]
fn the_title_of_the_form_is_a_sentence_of_the_module() {
    let session = session_of(Some(Arc::new(Brings)));
    let title = session.page().title;
    assert_eq!(
        session.said(&title, &host(), &Locale::english()),
        "This is you"
    );
}

#[test]
fn a_module_without_words_leaves_the_id() {
    let session = session_of(None);
    let title = session.page().title;
    assert_eq!(session.said(&title, &host(), &Locale::english()), title);
}
