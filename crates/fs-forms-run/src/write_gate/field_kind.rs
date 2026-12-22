//! The kind of field a parameter of a command is drawn as, from the declaration of the module: a colour (by its name, its type word
//! or its choices), else a choice when the module lists answers, else the declared art (a time is a day and a time), else the word
//! the module writes in `"type"`. A reference (whose kind of record is not declared) and every word the host does not know are a text.
//!
//! Pattern: Strategy in a Registry - one [`FieldKind`] per type word, found by that word; a new word is a new object and one line.

use std::sync::OnceLock;

use fs_components_core::ask::AskKind;
use fs_components_widgets::named_children::{Keyed, Registry};
use fs_kernel_interfaces::forms::Art;

use crate::command_params::{Param, ParamKind};

/// Pattern: Adapter - the question "which field asks for this?" on the parameter of the contract (`fs_module::Param`).
pub(super) trait AskedAs {
    /// The kind of field; `say` makes the word ids of the choices sentences.
    fn ask_kind(&self, say: &dyn Fn(&str) -> String) -> AskKind;
}

/// Pattern: Strategy in a Registry - one kind of field; [`Keyed::key`] is the type word it answers to.
trait FieldKind: Keyed + Send + Sync {
    /// Whether the parameter is of this kind whatever else it declares (asked before its choices and its art).
    fn claims(&self, _param: &Param) -> bool {
        false
    }

    /// Whether this kind is asked before the others whatever the order of the registry (a kind that must never be taken for another:
    /// a secret). Default: no.
    fn outranks(&self) -> bool {
        false
    }

    /// The field; `options` are the declared answers as `(value, sentence)`.
    fn ask(&self, options: Vec<(String, String)>) -> AskKind;
}

/// A type word that is a field without anything of its own.
struct Word(&'static str, AskKind);

impl Keyed for Word {
    fn key(&self) -> &'static str {
        self.0
    }
}

impl FieldKind for Word {
    fn ask(&self, _options: Vec<(String, String)>) -> AskKind {
        self.1.clone()
    }
}

/// A colour parameter: it is named `color` (RFC 8984 `color`; no choices = the default palette of the dialog), or its type is the word
/// `color`, or every choice it lists is a colour (a palette name `color-0`..`color-6` of the theme, or a CSS hex colour).
struct Colour;

impl Keyed for Colour {
    fn key(&self) -> &'static str {
        "color"
    }
}

impl FieldKind for Colour {
    fn claims(&self, p: &Param) -> bool {
        let colourish = |v: &str| {
            v.starts_with('#')
                || v.strip_prefix("color-")
                    .is_some_and(|n| n.parse::<u8>().is_ok())
        };
        p.name == self.key()
            || matches!(&p.kind, Some(ParamKind::Other(w)) if w == self.key())
            || (!p.choices.is_empty() && p.choices.iter().all(|c| colourish(&c.value)))
    }

    fn ask(&self, palette: Vec<(String, String)>) -> AskKind {
        AskKind::Color { palette }
    }
}

/// A secret parameter (its type word is `secret`, the basic type `Secret` of the contract): a masked single-line entry whose text goes
/// straight to the vault port of the host (`AskEnv::secrets`), never to the form. It outranks every other kind (the registry is ordered by word, a secret named `color` must stay a secret): a secret is never a
/// colour, never a choice (no list of answers shows a secret), and a declared default or example is not shown (the component drops it).
struct Secret;

impl Keyed for Secret {
    fn key(&self) -> &'static str {
        "secret"
    }
}

impl FieldKind for Secret {
    fn outranks(&self) -> bool {
        true
    }

    fn claims(&self, p: &Param) -> bool {
        matches!(&p.kind, Some(ParamKind::Other(w)) if w == self.key())
    }

    fn ask(&self, _options: Vec<(String, String)>) -> AskKind {
        AskKind::Secret
    }
}

/// Every type word outside the art list there is a field for.
fn all() -> &'static Registry<dyn FieldKind> {
    static ALL: OnceLock<Registry<dyn FieldKind>> = OnceLock::new();
    ALL.get_or_init(|| {
        let kinds: [Box<dyn FieldKind>; 6] = [
            Box::new(Secret),
            Box::new(Colour),
            Box::new(Word("date", AskKind::Date)),
            Box::new(Word("time-of-day", AskKind::Time)),
            Box::new(Word("multiline", AskKind::Multiline)),
            Box::new(Word("bool", AskKind::Flag)),
        ];
        let mut all: Registry<dyn FieldKind> = Registry::new();
        for kind in kinds {
            // a refusal (a key taken twice) would be a mistake of this list; the tests see it
            let _ = all.register(kind);
        }
        all
    })
}

impl AskedAs for Param {
    fn ask_kind(&self, say: &dyn Fn(&str) -> String) -> AskKind {
        let options: Vec<(String, String)> = self
            .choices
            .iter()
            .map(|c| (c.value.clone(), say(&c.label)))
            .collect();
        let claimed = all()
            .iter()
            .find(|k| k.outranks() && k.claims(self))
            .or_else(|| all().iter().find(|k| k.claims(self)));
        if let Some(kind) = claimed {
            return kind.ask(options);
        }
        if !options.is_empty() {
            return AskKind::Choice { options };
        }
        // the one place that tells the arts of the contract apart for a dialog
        match &self.kind {
            Some(ParamKind::Art(Art::Number)) => AskKind::Number,
            Some(ParamKind::Art(Art::Flag)) => AskKind::Flag,
            Some(ParamKind::Art(Art::Time)) => AskKind::DateTime,
            Some(ParamKind::Other(word)) => all()
                .get(word)
                .map_or(AskKind::Text, |kind| kind.ask(options)),
            _ => AskKind::Text,
        }
    }
}
