//! The drawing context of a window (`Ctx`): its style, records, words, actions and overlays, the vault input of the host included.
//!
//! Pattern: Factory - one function makes the context; the host's ports arrive as arguments (never fetched).

use std::sync::Arc;

use fs_components_form::secret::{NoSecretSink, SecretSink};
use fs_components_mf2::{DateData, Mf2Texts, date_names};
use fs_components_words::Locale;

use super::component_words;
use crate::after_write::AfterWrite;
use crate::clock::Clock;
use crate::draw::Ctx;
use crate::module_words::SayChain;
use crate::records::Records;
use crate::referenced::NoReferencedActions;
use crate::style::{StyleSource, resolve};
use crate::view::View;

/// What a window gets from around it for its context: the hook after a write, the clock and the date data.
type Dated = (AfterWrite, Arc<dyn Clock>, Arc<dyn DateData>);

/// The drawing context of a window: the style (asked again at every drawing), the records, the words of the components, the actions.
pub(crate) fn ctx_of(
    texts: &Mf2Texts,
    locale: &Locale,
    view: &View,
    records: Arc<dyn Records>,
    program_style: Arc<dyn StyleSource>,
    around: Dated,
) -> Ctx {
    ctx_with_secrets(
        texts,
        locale,
        view,
        records,
        program_style,
        (around, Arc::new(NoSecretSink)),
    )
}

/// [`ctx_of`] with the vault input the host hands in (`Sources::secrets`): where the text typed into a secret field goes, and nowhere else.
pub(crate) fn ctx_with_secrets(
    texts: &Mf2Texts,
    locale: &Locale,
    view: &View,
    records: Arc<dyn Records>,
    program_style: Arc<dyn StyleSource>,
    ((after_write, clock, dates), secrets): (Dated, Arc<dyn SecretSink>),
) -> Ctx {
    for key in crate::head_words::unknown(&view.heads, &records.forms()) {
        eprintln!(
            "fs-forms-run: the description has a head word `{key}` that names no channel or field of the forms offered"
        );
    }
    // the words of the components are asked by key while drawing; they are read once, here, from the host's own MF2 files
    let said = SayChain::new(
        component_words(texts, &view.components, &view.heads),
        records.module_words().map(|m| m.in_locale(locale)),
    )
    .backed_by(locale);
    let named = view.style.clone();
    // the date data are injected at the port (`Sources::dates`, default `NoDates`: the neutral names, ISO forms, the first day of
    // the week from the locale); a host with a date package hands out `DateDir`, nothing is fixed here
    let dates = date_names(&*dates, locale);
    let overlays = crate::overlays_port::overlays(
        locale,
        &view.actions,
        {
            let (named, program_style) = (named.clone(), program_style.clone());
            Arc::new(move || resolve(named.as_deref(), program_style.current()))
        },
        (Arc::clone(&records), after_write.clone()),
        Arc::clone(&dates),
        secrets,
    );
    Ctx {
        overlays,
        style: Arc::new(move || resolve(named.as_deref(), program_style.current())),
        records,
        say: Arc::new(said),
        actions: Arc::new(view.actions.clone()),
        selections: Arc::new(crate::selection::Selections::of(view)),
        components: view.components.clone(),
        locale: locale.clone(),
        mounts: Arc::default(),
        after_write,
        feeds: Arc::new(view.feeds_now()),
        clock,
        dates,
        scope: crate::page_scope::HostScope::for_page(),
        panels: Arc::default(),
        views: crate::window_views::WindowViews::of(view),
        names: crate::part_names::PartNames::default(),
        referenced: Arc::new(NoReferencedActions),
    }
}
