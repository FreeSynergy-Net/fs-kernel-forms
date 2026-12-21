//! The body of a module form window: what it draws and what its Confirm does. A form without fields is a title, its lines and two
//! buttons; a form with fields is the dialog of its create command (`fields`), the SAME `CommandDialog` the list blocks open. Both
//! windows of a module form (the owner's and the first one of a run) draw it, so the drawing stands once.
//!
//! Pattern: Strategy (one [`FormBody`] per kind of page, chosen in ONE place, [`body_of`]).

use std::sync::Arc;

use fs_components_app::Element;
use fs_components_mf2::Mf2Texts;
use fs_components_widgets::{dialogs, states};
use fs_components_words::Locale;

use crate::module_form::{FormMode, ModuleFormSession};

mod buttons;
mod fields;

/// What a body tells the window it lives in.
#[derive(Clone)]
pub(crate) struct Hooks {
    /// The person is done with the window (accepted, or Cancel): a session that was not answered ends as `Cancelled`.
    pub done: Arc<dyn Fn() + Send + Sync>,
    /// Refused: the window stays and draws again.
    pub wake: Arc<dyn Fn() + Send + Sync>,
}

/// What a body is made from.
pub(crate) struct BodyParts {
    pub session: Arc<ModuleFormSession>,
    /// The language the body was given; [`BodyParts::locale`] is the one it is worded in NOW.
    pub given: Locale,
    pub live: crate::LiveLanguage,
    texts: Arc<Mf2Texts>,
    pub hooks: Hooks,
}

impl BodyParts {
    /// The parts of a body; its words are `texts` in `given` until the language of the session changes.
    pub(crate) fn new(
        session: Arc<ModuleFormSession>,
        (given, texts): (Locale, Arc<Mf2Texts>),
        hooks: Hooks,
    ) -> Self {
        Self {
            session,
            given,
            live: crate::LiveLanguage::now(),
            texts,
            hooks,
        }
    }

    /// The language the body is worded in now (read at each build, never kept).
    pub(crate) fn locale(&self) -> Locale {
        self.live.wanted(&self.given)
    }

    /// The words of the body in that language.
    pub(crate) fn texts(&self) -> Arc<Mf2Texts> {
        let now = self.locale();
        if now == self.given {
            Arc::clone(&self.texts)
        } else {
            Arc::new(crate::words::words(&now))
        }
    }
}

/// Pattern: Strategy – one kind of page of a module form.
pub(crate) trait FormBody: Send + Sync {
    /// The element of the page in a window of `height` pixels.
    fn build(&self, height: f32) -> Box<dyn Element>;

    /// The Confirm button of the page: the test seam of the owners presses it (no code may confirm for the person).
    #[cfg(feature = "testing")]
    fn press_confirm(&self);
}

/// The body of the page of `parts.session`. The one place that tells the modes apart for drawing; a record form has no body yet
/// ([`ModuleFormSession::undrawable`] refuses it before).
pub(crate) fn body_of(parts: BodyParts) -> Arc<dyn FormBody> {
    match parts.session.page().mode {
        FormMode::Edit => Arc::new(fields::Fields::new(parts)),
        _ => Arc::new(buttons::Buttons::new(parts)),
    }
}

/// The sheet every body needs (the fields' own sheets come with the shell of the window).
pub(crate) fn styles() -> String {
    format!("{}{}", states::STYLES, dialogs::STYLES)
}
