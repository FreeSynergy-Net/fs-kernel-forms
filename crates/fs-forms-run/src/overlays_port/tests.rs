//! Tests: what the overlays of a window say, and what "Undo" tells.
//!
//! Pattern: none (tests).

use super::*;

fn texts(lang: &str) -> Mf2Texts {
    crate::words::words(&locale(lang))
}

fn locale(lang: &str) -> Locale {
    Locale::from_posix(lang).expect("a locale")
}

/// [`said`] of a window over records that bring no words.
fn heard(lang: &str, actions: &[ActionView], key: &str) -> Option<String> {
    let (t, l) = (texts(lang), locale(lang));
    said(&t, actions, (&l, &ModuleSaid::default()), key)
}

#[test]
fn every_reason_and_the_toast_have_a_sentence_in_both_languages_never_the_raw_key() {
    for lang in ["en", "de"] {
        let toast = heard(lang, &[], "toast.undo").unwrap();
        assert!(
            !toast.is_empty() && !toast.starts_with("host-"),
            "{lang}: {toast}"
        );
        let codes = codes();
        assert_eq!(codes.len(), 19, "{lang}: the codes are data");
        for fallback in crate::refusal_id::FALLBACK_CODES {
            assert!(!codes.iter().any(|c| c == fallback), "{fallback} listed");
            assert!(reason(&texts(lang), fallback).is_none());
        }
        for code in &codes {
            for key in [
                crate::refusal_id::text_id(code),
                format!("menu.refused.{code}"),
                format!("reason.{code}"),
            ] {
                let s = heard(lang, &[], &key).unwrap();
                assert!(
                    !s.is_empty() && !s.starts_with("host-"),
                    "{lang}: {key} -> {s}"
                );
            }
        }
    }
}

#[test]
fn a_key_that_names_no_code_is_left_to_the_caller_and_done_names_the_action() {
    assert_eq!(heard("en", &[], "unrelated"), None);
    // a sentence that is already there is not taken for a code
    assert_eq!(heard("en", &[], "reason.This is a sentence"), None);
    let a = ActionView {
        source: crate::SourceId::UNSAID,
        trigger: "menu".into(),
        at: None,
        command: "person.delete".into(),
        open: None,
        confirm: true,
        label: "Delete".into(),
        hint: String::new(),
    };
    assert_eq!(
        heard("en", &[a], "menu.done.person.delete").as_deref(),
        Some("Delete: done")
    );
}

#[test]
fn a_refused_create_is_a_sentence_in_both_languages_never_the_bare_code() {
    for lang in ["en", "de"] {
        for code in [
            "form-source-rejected",
            "some-module-code",
            "unsupported",
            "no-say",
        ] {
            let s = heard(lang, &[], &format!("reason.{code}")).unwrap();
            assert!(
                s != code && !s.starts_with("host-"),
                "{lang}: {code} -> {s}"
            );
            assert!(s.len() > code.len(), "{lang}: {code} -> {s}");
        }
    }
}

/// Records with a history of `steps` that take the step back as `answer` says.
struct Steps {
    steps: usize,
    answer: fs_kernel_decision::RequestAnswer,
}

impl Records for Steps {
    fn side(&self) -> Vec<crate::records::SideItem> {
        Vec::new()
    }
    fn history(&self) -> fs_objects::UndoState {
        fs_objects::UndoState {
            undoable: self.steps,
            redoable: 0,
        }
    }
    fn step_back(&self, _redo: bool) -> fs_kernel_decision::RequestAnswer {
        self.answer.clone()
    }
}

/// What "Undo" said for these records, and whether the menus were told.
fn said_by(steps: usize, answer: fs_kernel_decision::RequestAnswer) -> (Vec<String>, bool) {
    let said = Arc::new(std::sync::Mutex::new(Vec::new()));
    let (sink, told) = (
        said.clone(),
        Arc::new(std::sync::atomic::AtomicBool::new(false)),
    );
    let after = AfterWrite::default();
    let flag = told.clone();
    after.set(move || flag.store(true, std::sync::atomic::Ordering::SeqCst));
    let undo = undo_with(
        Arc::new(Steps { steps, answer }),
        Locale::english(),
        after,
        Arc::new(move |t| sink.lock().unwrap().push(t)),
    );
    undo();
    let said = said.lock().unwrap().clone();
    (said, told.load(std::sync::atomic::Ordering::SeqCst))
}

#[test]
fn undo_says_what_came_of_it_done_nothing_to_undo_or_the_refusal_with_its_code_and_never_nothing() {
    let (done, told) = said_by(1, crate::accepted());
    assert_eq!(done.len(), 1, "{done:?}");
    assert!(told, "the menus follow");
    let (nothing, _) = said_by(0, crate::accepted());
    assert_eq!(
        nothing.len(),
        1,
        "an undo with no step says so: {nothing:?}"
    );
    let (refused, _) = said_by(1, crate::refused("conflict"));
    assert_eq!(refused.len(), 1);
    assert!(
        refused[0].contains("conflict"),
        "the refusal shows its code: {refused:?}"
    );
}
