//! A window whose host answers the standard lines, and what such a window gets from around it.
//!
//! Pattern: Facade over [`super::window_hosted`].

use std::sync::Arc;

use fs_components_app::{AppError, AppWidget};
use fs_components_form::secret::{NoSecretSink, SecretSink};
use fs_components_mf2::{DateData, Mf2Texts, NoDates};
use fs_components_words::Locale;

use crate::after_write::AfterWrite;
use crate::compose::Composition;
use crate::open_with::Switch;
use crate::panel_slot::PanelSlot;
use crate::records::{NoRecords, Records};
use crate::referenced::{NoReferencedActions, ReferencedActions};
use crate::settings_open::SettingsOpener;
use crate::style::{StyleCell, StyleSource};
use crate::view::View;
use fs_kernel_types::{Clock, SystemClock};

/// What a window gets from around it: its clock, the date data, the way to the settings and the slot of its panels.
pub(crate) type Around = (
    Arc<dyn Clock>,
    Arc<dyn DateData>,
    Option<Arc<SettingsOpener>>,
    Arc<PanelSlot>,
    Option<Arc<Switch>>,
    (
        Arc<dyn ReferencedActions>,
        Arc<dyn SecretSink>,
        Option<Arc<fs_settings::Settings>>,
    ),
);

/// [`super::app`] whose line `app.settings` opens the settings with `settings`; `None` keeps it locked.
///
/// # Errors
/// The shell could not be made.
pub fn app_hosted(
    texts: &Mf2Texts,
    locale: &Locale,
    view: &View,
    comp: &Composition,
    settings: Option<Arc<SettingsOpener>>,
) -> Result<AppWidget, AppError> {
    super::window_hosted(
        texts,
        locale,
        view,
        comp,
        Arc::new(NoRecords),
        Arc::new(StyleCell::default()),
        (
            Arc::new(SystemClock),
            Arc::new(NoDates),
            settings,
            Arc::default(),
            None,
            (Arc::new(NoReferencedActions), Arc::new(NoSecretSink), None),
        ),
    )
    .map(|(widget, ..)| widget)
}

/// The scope of each page of a window, by page id.
pub(crate) type PageScopes = Vec<(String, Arc<crate::page_scope::HostScope>)>;

/// [`app_styled`], the hook its gates fire after an accepted write, and the scope of each page (tests choose in them).
pub(crate) fn window_parts(
    texts: &Mf2Texts,
    locale: &Locale,
    view: &View,
    comp: &Composition,
    records: Arc<dyn Records>,
    program_style: Arc<dyn StyleSource>,
    (clock, dates): (Arc<dyn Clock>, Arc<dyn DateData>),
) -> Result<(AppWidget, AfterWrite, PageScopes), AppError> {
    super::window_hosted(
        texts,
        locale,
        view,
        comp,
        records,
        program_style,
        (
            clock,
            dates,
            None,
            Arc::default(),
            None,
            (Arc::new(NoReferencedActions), Arc::new(NoSecretSink), None),
        ),
    )
}
