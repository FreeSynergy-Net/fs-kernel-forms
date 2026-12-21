//! A form shown as a panel of the window it was opened from: its page is made as for a frontend of its own and put into the slot.
//!
//! Pattern: Strategy (a [`FormPlace`] beside the window of its own).

use std::sync::Arc;

use fs_components_words::Locale;

use crate::after_write::AfterWrite;
use crate::form_place::{FormPlace, OpenedForm};
use crate::frontend_cell::{FrontendCell, root_page};
use crate::panel::{Embedded, Panels};
use crate::panel_slot::PanelSlot;
use crate::repaint::BlincRepaint;
use crate::style::StyleSource;
use crate::view::Coded;
use crate::window_owner::WindowId;
use crate::words::{session_locale, words};

/// A panel in the window of `slot`, in the language of the session (read at each opening) and its style.
pub(crate) struct PanelPlace {
    /// `None`: the language of the session, read at each opening; `Some`: a fixed language (a picture, a test).
    locale: Option<Locale>,
    pub style: Arc<dyn StyleSource>,
    pub slot: Arc<PanelSlot>,
}

impl PanelPlace {
    /// The place of a window that takes panels; its [`PanelPlace::slot`] is the one to give to that window.
    pub(crate) fn of_window(style: Arc<dyn StyleSource>) -> Self {
        Self::made(None, style)
    }

    /// As [`Self::of_window`], in the fixed language `locale`.
    #[cfg(test)]
    pub(crate) fn of_window_in(locale: &Locale, style: Arc<dyn StyleSource>) -> Self {
        Self::made(Some(locale.clone()), style)
    }

    fn made(locale: Option<Locale>, style: Arc<dyn StyleSource>) -> Self {
        let word = words(&locale.clone().unwrap_or_else(session_locale)).plain("host-panel-close");
        Self {
            locale,
            style,
            slot: PanelSlot::for_window(word, Arc::new(BlincRepaint)),
        }
    }
}

impl FormPlace for PanelPlace {
    fn show(
        &self,
        key: &WindowId,
        head: &str,
        opened: OpenedForm,
        on_closed: Box<dyn FnOnce() + Send>,
    ) -> Result<(), Coded> {
        // the language is read now, at this build: the person may have changed it since the window opened
        let locale = self.locale.clone().unwrap_or_else(session_locale);
        self.slot
            .set_close_word(words(&locale).plain("host-panel-close"));
        let page = root_page(
            &words(&locale),
            &locale,
            &opened.view,
            &opened.composition,
            opened.records,
            Arc::clone(&self.style),
            &Panels::new(),
            AfterWrite::default(),
        );
        let child = Embedded(FrontendCell::new(page));
        self.slot
            .open(key.clone(), head.to_owned(), child, on_closed);
        Ok(())
    }

    fn close(&self, key: &WindowId) -> bool {
        self.slot.close(key)
    }
}
