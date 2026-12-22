//! Tests: a parameter of the type word `secret` is drawn as the masked secret entry (never a text, never a choice, never a colour), its
//! argument is the id of the vault entry and nothing else, and a host with no vault refuses (fail closed).
//!
//! The typed text itself is the component's: `fs-components-app/tests/command_dialog_secret.rs` types the canary through the window and
//! finds it only at the sink. Here the forms layer is proved on its side of the line: the mapping, the argument, the default sink.
//!
//! Pattern: none (tests). Mutants (by hand, red): the word left out of the list (a text field); `Secret` after `Colour` (a secret named
//! `color` is a palette); the arm `WriteValue::Secret` left out (the call is refused as an unsupported value); the default of
//! `Sources::secrets` a sink that accepts.

use std::sync::Arc;

use fs_components_core::ask::AskKind;
use fs_components_core::form_write::{FormWrite, Gesture, WriteArg, WriteValue};
use fs_components_form::secret::{NoSecretSink, SecretSink, TypedSecret};
use fs_kernel_types::{ObjectId, Secret, SecretId};

use super::WriteGate;
use super::contract_tests::{cmd, fields, gate_of, typed};
use super::fire_tests::{PLACE, action};
use crate::command_params::{Choice, ParamKind, declared, param};
use crate::write::fixture::{CREATE, FakeWriter, data, records};

const CANARY: &str = "CANARY-9d2e-forms-secret";

fn secret(name: &str) -> crate::command_params::Param {
    typed(name, Some(ParamKind::Other("secret".into())))
}

#[test]
fn the_word_secret_is_the_masked_entry_before_every_other_kind() {
    let mut chosen = secret("token");
    chosen.choices = vec![Choice::new("a", "x"), Choice::new("b", "y")];
    let mut plain = typed("note", Some(ParamKind::Other("secrets".into())));
    plain.choices = Vec::new();
    let params = vec![
        secret("token"),
        chosen,
        secret("color"),
        plain,
        typed("note2", None),
    ];
    let (g, _) = gate_of(vec![cmd("x.connect", params)], &[], "menu", "x.connect");
    let ask = g
        .ask_of(Gesture::menu_entry("x.connect"), Some("k"))
        .unwrap()
        .unwrap();
    let kinds: Vec<_> = fields(&ask).iter().map(|f| f.kind.clone()).collect();
    assert_eq!(
        kinds,
        [
            AskKind::Secret,
            AskKind::Secret,
            AskKind::Secret,
            AskKind::Text,
            AskKind::Text
        ]
    );
    assert!(
        fields(&ask)[..3].iter().all(|f| f.kind.is_secret()),
        "the component calls them secret"
    );
}

#[test]
fn the_argument_of_a_secret_is_the_id_of_the_vault_entry_and_never_a_text() {
    let w = Arc::new(FakeWriter::default());
    let mut r = records(&w, data());
    r.declared = vec![declared(CREATE, vec![param("token", true)])];
    let gate = WriteGate {
        source: crate::SourceId::UNSAID,
        records: Arc::new(r),
        actions: Arc::new(vec![action(Some(PLACE), "quick-add", CREATE)]),
        form: "cards-in-columns".into(),
        block: "calendar-grid".into(),
        place: PLACE.into(),
        after: crate::after_write::AfterWrite::default(),
        say: crate::write_gate::identity_say(),
    };
    let id = SecretId::new(ObjectId([7; 16]));
    let args = [WriteArg {
        name: "token".into(),
        value: WriteValue::Secret(id),
    }];
    gate.fire(Gesture::new("quick-add").answered(), None, &args)
        .expect("accepted: a secret value is a known kind of value");
    let calls = w.calls.lock().unwrap();
    assert_eq!(calls.len(), 1);
    assert_eq!(calls[0].args, [("token".to_owned(), id.to_string())]);
    assert!(!format!("{:?}", calls[0].args).contains(CANARY));
}

#[test]
fn a_host_without_a_vault_refuses_and_keeps_nothing() {
    use crate::{NoSources, Sources};
    let sink = NoSources.secrets();
    let typed: TypedSecret = Secret::new(CANARY.to_owned());
    let why = sink.submit(typed).expect_err("no vault: refused");
    assert_eq!(why.code, "unsupported");
    assert!(!format!("{why:?}").contains(CANARY));
    // the default is the null object of the component, not a sink of this crate
    assert!(NoSecretSink.submit(Secret::new(CANARY.to_owned())).is_err());
}
