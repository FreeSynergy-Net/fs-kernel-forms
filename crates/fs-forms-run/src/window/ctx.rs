//! The drawing context of a window (`Ctx`): its style, records, words, actions and overlays, the vault input of the host included.
//!
//! Pattern: Factory - one function makes the context; the host's ports arrive as arguments (never fetched).

use std::sync::Arc;

use fs_components_form::secret::{NoSecretSink, SecretSink};
use fs_components_mf2::{DateData, Mf2Texts};
use fs_components_words::Locale;

use super::localized;
use crate::after_write::AfterWrite;
use crate::draw::Ctx;
use crate::records::Records;
use crate::referenced::NoReferencedActions;
use crate::style::{StyleSource, resolve};
use crate::view::View;
use fs_kernel_types::Clock;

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
    for key in crate::enum_words::unresolved(&view.heads, &records.forms()) {
        eprintln!(
            "fs-forms-run: the description has an enum word `{key}` that names no choice of any field of the forms offered"
        );
    }
    let inputs = Arc::new(localized::Inputs::of(
        view,
        (Arc::clone(&records), program_style.clone()),
        (after_write.clone(), dates),
        secrets,
    ));
    // the parts that depend on the language are made once per language and shared by every page of the window (`Ctx::in_language`)
    let first = localized::localized(texts, locale, &inputs);
    let named = view.style.clone();
    let relocalize = localized::Relocalize::of({
        let inputs = Arc::clone(&inputs);
        move |now: &Locale| localized::localized(&crate::words::words(now), now, &inputs)
    })
    .started(locale, &first);
    Ctx {
        overlays: first.overlays,
        relocalize,
        style: Arc::new(move || resolve(named.as_deref(), program_style.current())),
        records,
        say: first.say,
        actions: Arc::new(view.actions.clone()),
        selections: Arc::new(crate::selection::Selections::of(view)),
        components: view.components.clone(),
        locale: locale.clone(),
        mounts: Arc::default(),
        after_write,
        feeds: Arc::new(view.feeds_now()),
        clock,
        dates: first.dates,
        scope: crate::page_scope::HostScope::for_page(),
        panels: Arc::default(),
        views: crate::window_views::WindowViews::of(view),
        names: crate::part_names::PartNames::default(),
        referenced: Arc::new(NoReferencedActions),
        program_settings: None,
    }
}
