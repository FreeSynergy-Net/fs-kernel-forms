//! A page that is built in the language the session has NOW, not the one it was made in.
//!
//! Pattern: Strategy by delegation to `Ctx::in_language` (the parts of the window are made once per language and shared).

use fs_components_app::Element;
use fs_components_widgets::states;
use fs_components_words::{Locale, Localized as _};

use crate::page::Page;
use fs_components::blinc::layout::div::{Div, div};

impl Page {
    /// This page in the language `locale`: its sentences, labels and context.
    fn in_language(&self, locale: &Locale) -> Self {
        Self {
            ctx: self.ctx.in_language(locale),
            empty: crate::words::words(locale).plain("host-page-empty"),
            labels: states::Labels::for_locale(locale),
            ..self.clone()
        }
    }

    /// The build of this page in the language the session has now, or `None` when that is the one the page was made in.
    pub(crate) fn in_session_language(&self, width: f32, height: f32) -> Option<Box<dyn Element>> {
        let now = self.ctx.relocalize.wanted(&self.ctx.locale);
        (now != self.ctx.locale).then(|| {
            let page = self.in_language(&now);
            page.ctx.overlays.tick();
            page.watch.tick();
            Box::new(page.shell(width, height)) as Box<dyn Element>
        })
    }
}

/// A block or frame this host has no drawing for: a placeholder that names it.
pub(crate) fn skeleton(place: &str, name: &str) -> Div {
    div().child(states::Skeleton::new(&format!("{place} ({name})")).build())
}
