//! Where an opened form appears: a window of its own here; other places are further objects behind [`FormPlace`]. Whoever opens a
//! form (loads, filters, words it) hands it over as [`OpenedForm`] and does not know where it is shown.
//!
//! Pattern: Strategy (`FormPlace`): one object per place; a new place is a new object, nothing else changes.

use std::sync::Arc;

use fs_components_words::Locale;

use crate::compose::Composition;
use crate::records::Records;
use crate::view::{Coded, View};
use crate::window_owner::WindowId;
use crate::window_owner::host::Surfaces;
use crate::words::words;

/// A form ready to be shown: its description, what the catalog made of it and its records.
pub struct OpenedForm {
    /// The description, worded.
    pub view: View,
    /// The blocks of its pages.
    pub composition: Composition,
    /// Its records; they live as long as the form is shown.
    pub records: Arc<dyn Records>,
}

/// Pattern: Strategy: where an opened form appears.
pub trait FormPlace: Send + Sync {
    /// Shows `opened` under the name `key` with the line `head`; `on_closed` runs once when it is closed again.
    ///
    /// # Errors
    /// The code that says why nothing is shown (`on_closed` is not run then).
    fn show(
        &self,
        key: &WindowId,
        head: &str,
        opened: OpenedForm,
        on_closed: Box<dyn FnOnce() + Send>,
    ) -> Result<(), Coded>;

    /// Closes what is shown under `key`; `false` when this place has nothing it can close there (a window is closed by the person).
    fn close(&self, _key: &WindowId) -> bool {
        false
    }
}

/// A window of its own. The head is the title the window takes from the description itself.
pub struct WindowPlace {
    /// `None`: the language of the session, read at each opening; `Some`: a fixed language (a picture, a test).
    locale: Option<Locale>,
    surfaces: Arc<dyn Surfaces>,
}

impl WindowPlace {
    /// Windows in the fixed language `locale`, opened through `surfaces`.
    pub fn new(locale: Locale, surfaces: Arc<dyn Surfaces>) -> Self {
        Self {
            locale: Some(locale),
            surfaces,
        }
    }

    /// Windows in the language of the session (it follows `fs.shell.language`), opened through `surfaces`.
    pub fn following(surfaces: Arc<dyn Surfaces>) -> Self {
        Self {
            locale: None,
            surfaces,
        }
    }
}

impl FormPlace for WindowPlace {
    fn show(
        &self,
        _key: &WindowId,
        _head: &str,
        opened: OpenedForm,
        on_closed: Box<dyn FnOnce() + Send>,
    ) -> Result<(), Coded> {
        let locale = self.locale.clone().unwrap_or_else(crate::session_locale);
        let app = crate::window::app_with(
            &words(&locale),
            &locale,
            &opened.view,
            &opened.composition,
            opened.records,
        )
        .map_err(|e| Coded::new("host-notice-window-failed").with("cause", e.to_string()))?;
        self.surfaces.show(app, on_closed)
    }
}
