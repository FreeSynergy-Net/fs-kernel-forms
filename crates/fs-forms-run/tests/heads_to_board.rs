//! The lanes the host matched (`placed`) reach the board component: `FormInput::heads` of the cards is `None` when no lane list is asked,
//! `Missing` when it is asked and not usable (the notice stays), `Rows` with the key and label `align` made otherwise; the component
//! turns them into the bands (its own tests). The decision stays in `lanes.rs`; nothing here decides again.
//!
//! Mutants: heads of the input ignored (`rows_become_bands_in_order_with_the_empty_one`, `missing_says_so_and_none_draws_no_lanes`).
//!
//! Pattern: none (tests).
mod lanes_support;

use fs_components_core::form_read::{FieldValue, HeadRow, Heads};
use fs_forms_run::placed;
use lanes_support::{
    all_forms, card, cards_entry, codes, feeds, is_missing, is_off, lane, lanes_rows, on, records,
    rows_entry,
};

fn head(key: &str, label: &str) -> HeadRow {
    HeadRow::new(key, label)
}

#[test]
fn rows_become_bands_in_order_with_the_empty_one() {
    let p = placed(&records(all_forms()), "board", &feeds());
    // the cards carry names: keys are names (the one decision of `align`), labels the display names; Cleo has no card
    assert_eq!(
        p.input.heads,
        Some(Heads::Rows(vec![
            head("Anna", "Anna"),
            head("Ben", "Ben"),
            head("Cleo", "Cleo")
        ]))
    );
    let (grouping, heads) = on(&p.lanes);
    assert_eq!(grouping, "assignee");
    let keys: Vec<_> = heads.iter().map(|h| h.key.as_str()).collect();
    assert_eq!(keys, ["Anna", "Ben", "Cleo"]);
}

#[test]
fn iri_keys_and_display_labels_pass_unchanged() {
    let mut forms = all_forms();
    forms[0] = cards_entry(vec![card("t1", "urn:p:anna")]);
    let p = placed(&records(forms), "board", &feeds());
    let Some(Heads::Rows(rows)) = p.input.heads else {
        panic!("rows");
    };
    assert_eq!(rows[0], head("urn:p:anna", "Anna"));
    assert_eq!(rows[2], head("urn:p:cleo", "Cleo"));
}

#[test]
fn missing_says_so_and_none_draws_no_lanes() {
    // asked, list not installed: Missing for the component AND the notice of the host stays
    let p = placed(&records(vec![all_forms().remove(0)]), "board", &feeds());
    assert_eq!(p.input.heads, Some(Heads::Missing));
    assert_eq!(codes(&p)[0], "host-notice-lanes-missing");
    assert!(is_missing(&p.lanes));
    // not asked: None, plain columns, nothing to say
    let mut f = feeds();
    f[0].heads = Vec::new();
    let p = placed(&records(all_forms()), "board", &f);
    assert_eq!(p.input.heads, None);
    assert_eq!(p.notices, vec![]);
    assert!(is_off(&p.lanes));
}

#[test]
fn one_decision_the_input_agrees_with_the_plan_of_the_host() {
    for forms in [all_forms(), vec![all_forms().remove(0)]] {
        let p = placed(&records(forms), "board", &feeds());
        assert_eq!(
            p.input.heads,
            p.lanes.grouping().map(|_| p.lanes.heads().clone()),
            "the heads the block is given are the heads of the choice"
        );
    }
}

#[test]
fn a_card_with_two_people_stands_in_two_lanes_and_the_empty_lane_stays() {
    let mut forms = all_forms();
    let mut two = card("t1", "Anna");
    two.values.retain(|(c, _)| c != "assignee");
    two.values.push((
        "assignee".into(),
        vec![
            FieldValue::new("assignee", "Anna"),
            FieldValue::new("assignee", "Ben"),
        ],
    ));
    forms[0] = cards_entry(vec![two]);
    forms[2] = rows_entry(2, "Lane", true, {
        let mut r = lanes_rows();
        r.push(lane("urn:p:dora", "Dora"));
        r
    });
    let p = placed(&records(forms), "board", &feeds());
    let (_, heads) = on(&p.lanes);
    let keys: Vec<_> = heads.iter().map(|h| h.key.as_str()).collect();
    assert_eq!(
        keys,
        ["Anna", "Ben", "Cleo", "Dora"],
        "the empty lane has a head"
    );
    assert_eq!(heads[0], HeadRow::new("Anna", "Anna"));
    // the card is in both of its lanes: the values stay in the card for the component to place
    assert_eq!(p.input.rows[0].all("assignee"), ["Anna", "Ben"]);
}
