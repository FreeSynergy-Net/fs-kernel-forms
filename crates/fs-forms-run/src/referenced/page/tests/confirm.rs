//! The step before an action that brings other things, and the set the command is handed.
//!
//! Pattern: none (tests).

use std::sync::atomic::{AtomicUsize, Ordering};

use super::*;

/// What the yes of the open step does.
fn yes(page: &ReferencedPage, round: u64) {
    let pending = lock(&page.state).pending.clone().expect("a step");
    press(
        &page.of,
        &page.state,
        round,
        (&*pending.invoke, &pending.with),
    );
}

#[test]
fn the_yes_hands_the_shown_set_to_the_command_and_nothing_else() {
    let fake = Fake {
        brings: true,
        ..Fake::default()
    };
    let got = fake.got.clone();
    let page = mounted(Arc::new(fake));
    let (groups, round) = page.groups();
    let action = &groups[0].actions[0];
    let ActionState::Enabled(invoke) = action.state() else {
        panic!("enabled");
    };
    ask(
        &page.state,
        round,
        0,
        action.brings().expect("brings"),
        invoke,
        action,
    );
    let round = lock(&page.state).round;
    yes(&page, round);
    assert_eq!(
        *got.lock().unwrap(),
        vec![vec!["fs-starter", "fs-maps-data"]]
    );

    let plain = Fake::default();
    let got = plain.got.clone();
    let page = mounted(Arc::new(plain));
    let (invoke, round) = first_enabled(&page);
    press(
        &page.of,
        &page.state,
        round,
        (&*invoke, &Companions::default()),
    );
    assert_eq!(*got.lock().unwrap(), vec![Vec::<String>::new()]);
}

#[test]
fn a_changed_set_is_said_and_the_actions_are_read_again() {
    let fake = Fake {
        changed: true,
        ..Fake::default()
    };
    let asked = fake.asked.clone();
    let page = mounted(Arc::new(fake));
    let (invoke, round) = first_enabled(&page);
    press(
        &page.of,
        &page.state,
        round,
        (&*invoke, &Companions::default()),
    );
    let said = lock(&page.state).refused.clone().expect("said");
    assert!(said.contains("has changed"), "{said}");
    let _ = page.groups();
    assert_eq!(asked.lock().unwrap().len(), 2);
}

/// A page whose first action brings other things, after its first press.
fn asked_to_confirm() -> (ReferencedPage, Arc<AtomicUsize>, u64) {
    let fake = Fake {
        brings: true,
        ..Fake::default()
    };
    let ran = fake.ran.clone();
    let page = mounted(Arc::new(fake));
    let (groups, round) = page.groups();
    let action = &groups[0].actions[0];
    let ActionState::Enabled(invoke) = action.state() else {
        panic!("enabled");
    };
    let with = action.brings().expect("brings");
    assert_eq!(with.all().len(), 2);
    ask(&page.state, round, 0, with, invoke, action);
    let round = lock(&page.state).round;
    (page, ran, round)
}

#[test]
fn an_action_that_brings_others_runs_only_on_the_yes() {
    let (page, ran, round) = asked_to_confirm();
    assert_eq!(
        ran.load(Ordering::SeqCst),
        0,
        "the first press runs nothing"
    );
    assert!(page.confirm_step(0, round).is_some());
    let _ = page.build(600.0, 400.0);
    yes(&page, round);
    assert_eq!(ran.load(Ordering::SeqCst), 1);
    let now = lock(&page.state).round;
    assert!(page.confirm_step(0, now).is_none());
}

#[test]
fn a_no_and_a_changed_record_run_nothing() {
    let (page, ran, round) = asked_to_confirm();
    super::super::confirm::dismiss(&page.state, round);
    let (invoke, _) = first_enabled(&page);
    // the yes of the closed step is stale
    press(
        &page.of,
        &page.state,
        round,
        (&*invoke, &Companions::default()),
    );
    assert_eq!(ran.load(Ordering::SeqCst), 0);
    let now = lock(&page.state).round;
    assert!(page.confirm_step(0, now).is_none());

    let (page, ran, round) = asked_to_confirm();
    let mut changed = lock(&page.state).input.clone();
    changed.rows.clear();
    page.refresh(changed);
    press(
        &page.of,
        &page.state,
        round,
        (&*invoke, &Companions::default()),
    );
    assert_eq!(ran.load(Ordering::SeqCst), 0);
    assert!(lock(&page.state).pending.is_none());
}
