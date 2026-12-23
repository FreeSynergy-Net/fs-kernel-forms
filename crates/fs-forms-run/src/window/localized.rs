//! The parts of a window's drawing context that depend on the language, made again when the language of the session changes.
//!
//! Pattern: Factory behind a cache — [`Relocalize`] makes the [`Localized`] parts for a language ONCE and shares them over every page
//! of the window (one overlay set for all its places); the next language makes them again. A `Ctx` takes them through
//! `Ctx::in_language`; nothing in it keeps a language the person has left.

use std::sync::{Arc, Mutex, PoisonError};

use fs_components_app::BlincOverlays;
use fs_components_mf2::{DateData, Mf2Texts, date_names};
use fs_components_words::DateNames;
use fs_components_words::Locale;

use fs_components_form::secret::SecretSink;

use super::component_words;
use crate::after_write::AfterWrite;
use crate::components::Components;
use crate::module_words::SayChain;
use crate::module_words::SayWith;
use crate::records::Records;
use crate::style::{StyleSource, resolve};
use crate::view::{ActionView, View};

/// What changes with the language: the sentences, the names of days and months, the overlays that say them.
#[derive(Clone)]
pub(crate) struct Localized {
    pub say: Arc<dyn SayWith>,
    pub dates: Arc<dyn DateNames>,
    pub overlays: Arc<BlincOverlays>,
}

/// What the parts are made from (all of it independent of the language).
pub(crate) struct Inputs {
    pub heads: Vec<(String, String)>,
    pub actions: Vec<ActionView>,
    pub named: Option<String>,
    pub records: Arc<dyn Records>,
    pub program_style: Arc<dyn StyleSource>,
    pub after_write: AfterWrite,
    pub dates: Arc<dyn DateData>,
    pub components: Components,
    pub secrets: Arc<dyn SecretSink>,
}

impl Inputs {
    /// Of the description `view` and what the window is given.
    pub(crate) fn of(
        view: &View,
        (records, program_style): (Arc<dyn Records>, Arc<dyn StyleSource>),
        (after_write, dates): (AfterWrite, Arc<dyn DateData>),
        secrets: Arc<dyn SecretSink>,
    ) -> Self {
        Self {
            heads: view.heads.clone(),
            actions: view.actions.clone(),
            named: view.style.clone(),
            records,
            program_style,
            after_write,
            dates,
            components: view.components.clone(),
            secrets,
        }
    }
}

/// The parts in `locale`, the sentences from `texts` (the caller's at the start, the words of the host at a change).
pub(crate) fn localized(texts: &Mf2Texts, locale: &Locale, from: &Inputs) -> Localized {
    // the words of the components are asked by key while drawing; they are read once per language, from the host's own MF2 files
    let said = SayChain::new(
        component_words(
            texts,
            &from.components,
            &crate::enum_words::resolve(&from.heads, &from.records.forms()),
        ),
        from.records.module_words().map(|m| m.in_locale(locale)),
    )
    .backed_by(locale);
    // the date data are injected at the port (`Sources::dates`, default `NoDates`: the neutral names, ISO forms, the first day of the
    // week from the locale); a host with a date package hands out `DateDir`, nothing is fixed here
    let dates = date_names(&*from.dates, locale);
    let style = {
        let (named, program) = (from.named.clone(), Arc::clone(&from.program_style));
        Arc::new(move || resolve(named.as_deref(), program.current()))
    };
    let overlays = crate::overlays_port::overlays(
        locale,
        &from.actions,
        style,
        (Arc::clone(&from.records), from.after_write.clone()),
        Arc::clone(&dates),
        Arc::clone(&from.secrets),
    );
    Localized {
        say: Arc::new(said),
        dates,
        overlays,
    }
}

type Make = Box<dyn Fn(&Locale) -> Localized + Send + Sync>;

struct Held {
    make: Make,
    /// The language of the session when the window was made: a session that still has it has not changed, and the window keeps the
    /// language it was given (a fixed one of a picture or a test stays).
    session_at_start: crate::LiveLanguage,
    last: Mutex<Option<(Locale, Localized)>>,
}

/// Makes the [`Localized`] parts for a language; empty (`Default`) for a context that has none to make (a fixed language).
#[derive(Clone, Default)]
pub(crate) struct Relocalize(Option<Arc<Held>>);

impl Relocalize {
    /// Made by `make` for each language, once.
    pub(crate) fn of(make: impl Fn(&Locale) -> Localized + Send + Sync + 'static) -> Self {
        Self(Some(Arc::new(Held {
            make: Box::new(make),
            session_at_start: crate::LiveLanguage::now(),
            last: Mutex::new(None),
        })))
    }

    /// The language the window is in NOW: the session's when the session changed since the window was made, else `own` (the one
    /// it was given). Without a maker, `own`.
    pub(crate) fn wanted(&self, own: &Locale) -> Locale {
        self.0
            .as_ref()
            .map_or_else(|| own.clone(), |held| held.session_at_start.wanted(own))
    }

    /// The parts for `locale` (made now when the last ones were made for another language); `None` without a maker.
    pub(crate) fn parts(&self, locale: &Locale) -> Option<Localized> {
        let held = self.0.as_ref()?;
        let mut last = held.last.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some((was, parts)) = last.as_ref()
            && was == locale
        {
            return Some(parts.clone());
        }
        let parts = (held.make)(locale);
        *last = Some((locale.clone(), parts.clone()));
        Some(parts)
    }

    /// Tells the cache which parts the window STARTED with, so the first build in that language makes nothing again.
    pub(crate) fn started(self, locale: &Locale, parts: &Localized) -> Self {
        if let Some(held) = &self.0 {
            *held.last.lock().unwrap_or_else(PoisonError::into_inner) =
                Some((locale.clone(), parts.clone()));
        }
        self
    }
}
