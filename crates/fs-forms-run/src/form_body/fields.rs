//! The page of a form with fields (`Edit`): the dialog of the create command (`CommandDialog`, the one the list blocks open), drawn
//! as the content of the window. The dialog checks a required field itself and says it at the field (nothing is sent); what is typed
//! stays in its inputs until the person confirms, the page rows never hold it. A refusal of the module shows in the dialog and ends
//! the session like on every module form page.
//!
//! Pattern: Strategy (one [`FormBody`]) over the Adapter `CommandDialog`; the question comes from the same gate as the lists' dialogs.

use std::sync::{Arc, OnceLock};

use fs_components_app::{AskEnv, AskWords, CommandDialog, Element};
use fs_components_core::ask::{AskItem, AskRefused, CommandAsk, ConfirmAsk};
use fs_components_fields::Look;
use fs_components_words::{Args, Localized, TextId, Words};

use super::{BodyParts, FormBody};
use crate::choice_records::RecordChoices;
use crate::module_form::ModuleFormSession;
use crate::style::{StyleCell, StyleSource};
use crate::view::Coded;

/// The room the frame of the dialog takes besides the fields, and the least the fields get.
const FRAME_HEIGHT: f32 = 190.0;
const LEAST_BODY: f32 = 160.0;

/// The body of a page with fields.
pub(super) struct Fields {
    parts: BodyParts,
    /// Made at the first drawing (the inputs need the running toolkit); clones share the inputs, so a redraw keeps the text.
    dialog: OnceLock<CommandDialog>,
}

/// The fields of a record that is made: they start with their defaults only, so an untouched default is sent too (the dialog
/// treats a started `values` as an edit and leaves it out).
fn fresh(items: &mut [AskItem]) {
    for item in items {
        match item {
            AskItem::Field(field) => field.values.clear(),
            AskItem::Group(group) => fresh(&mut group.items),
        }
    }
}

/// The sentence of a refusal code: the host's word for it, else the module's, else `None`.
fn reason_of(parts: &BodyParts, code: &str) -> Option<String> {
    let texts = &parts.texts;
    let host = texts.say(&TextId::new(format!("host-reason-{code}")), &Args::new());
    if host.is_found() {
        return Some(host.text().to_owned());
    }
    parts
        .session
        .said()
        .say(texts, &parts.locale, &TextId::new(code))
}

impl Fields {
    pub(super) fn new(parts: BodyParts) -> Self {
        Self {
            parts,
            dialog: OnceLock::new(),
        }
    }

    /// The question of the create command, titled like the window, with the explaining sentence of the form above the fields.
    fn ask(&self) -> Result<CommandAsk, Coded> {
        let p = &self.parts;
        let (said, texts, locale) = (
            p.session.said().clone(),
            Arc::clone(&p.texts),
            p.locale.clone(),
        );
        let mut ask = p.session.ask(Arc::new(move |id: &str| {
            said.say_or_id(&texts, &locale, &TextId::new(id))
        }))?;
        ask.title = p.session.title_text(&p.texts, &p.locale);
        fresh(&mut ask.items);
        if ask.confirm.is_none() {
            ask.confirm = p
                .session
                .explaining_text(&p.texts, &p.locale)
                .map(|message| ConfirmAsk {
                    message,
                    danger: false,
                });
        }
        Ok(ask)
    }

    fn env(&self) -> AskEnv {
        let p = &self.parts;
        let mut words = AskWords::for_locale(&p.locale);
        words.cancel = p.texts.plain("module-form-cancel");
        let parts = Arc::new(BodyParts {
            session: Arc::clone(&p.session),
            locale: p.locale.clone(),
            texts: Arc::clone(&p.texts),
            hooks: p.hooks.clone(),
        });
        AskEnv::new(Look::new(
            StyleCell::default().current(),
            crate::draw::dark(),
        ))
        .words(words)
        .say(Arc::new(move |key: &str| {
            key.strip_prefix("reason.")
                .and_then(|code| reason_of(&parts, code))
                .unwrap_or_else(|| key.to_owned())
        }))
        .choices(Arc::new(RecordChoices(p.session.records())))
        .id("module-form")
    }

    fn make(&self) -> CommandDialog {
        // `undrawable` has asked the same question before the window was made; a change of mind since then leaves the fields out
        // and the gate answers the Confirm with its code
        let ask = self.ask().unwrap_or_else(|_| CommandAsk {
            title: self
                .parts
                .session
                .title_text(&self.parts.texts, &self.parts.locale),
            items: Vec::new(),
            confirm: None,
        });
        let session: Arc<ModuleFormSession> = Arc::clone(&self.parts.session);
        let (done, wake) = (
            Arc::clone(&self.parts.hooks.done),
            Arc::clone(&self.parts.hooks.wake),
        );
        let yes = self.parts.texts.plain("module-form-confirm");
        CommandDialog::from_ask(&ask, self.env())
            .save_label(&yes)
            .on_submit(move |args| {
                session.submit_gesture(&args).map_err(|code| {
                    wake();
                    AskRefused {
                        field: code
                            .params
                            .iter()
                            .find(|(k, _)| k == "field")
                            .map(|(_, v)| v.clone()),
                        reason: code.code,
                    }
                })
            })
            .on_close(move || done())
    }

    fn dialog(&self) -> &CommandDialog {
        self.dialog.get_or_init(|| self.make())
    }
}

impl FormBody for Fields {
    fn build(&self, height: f32) -> Box<dyn Element> {
        let dialog = self.dialog().clone();
        let dialog = if height > 0.0 {
            dialog.max_body_height((height - FRAME_HEIGHT).max(LEAST_BODY))
        } else {
            dialog
        };
        Box::new(dialog.build())
    }

    #[cfg(feature = "testing")]
    fn press_confirm(&self) {
        self.dialog().submit();
    }
}
