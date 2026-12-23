//! The program window made from the description: fetch, open the records, compose, the widget. One function, so a run can make it NOW
//! (the normal run) or LATER (a run with a first act makes it when the form is done, so its records are opened after the modules
//! were started, never captured before).
//!
//! Pattern: Factory – `build` makes the program widget and says what a picture run must report (`shown`, `misfit`).

use std::path::PathBuf;
use std::sync::Arc;

use fs_components_app::AppWidget;

use crate::args::Config;
use crate::blocks::Blocks;
use crate::compose::compose;
use crate::error::HostError;
use crate::panel_place::PanelPlace;
use crate::run::{CODE_FAILURE, Fetched, end, fetch, other_frontends};
use crate::settings_open::SettingsOpener;
use crate::sources::Sources;
use crate::style::{StyleInUse, StyleSource};
use crate::view::View;
use crate::window::failure;
use crate::words::{session_locale, words};

/// What a program window is made of: the widget and the two things a picture run reports.
pub(crate) struct Built {
    pub(crate) widget: AppWidget,
    /// A layout problem shown in the window (ADR 0094 4).
    pub(crate) shown: Option<HostError>,
    /// A block whose module does not fit its form is locked with the codes of the match.
    pub(crate) misfit: bool,
}

/// What the program was told (`--color-scheme`) goes ahead of the desktop, and the style in use of the process is seeded
/// (`StyleFollows` changes it when a setting does). Before any window opens.
pub(crate) fn look(c: &Config) -> Arc<dyn StyleSource> {
    fs_components_render::use_color_scheme(c.scheme.map(crate::Appearance::scheme));
    Arc::new(StyleInUse::start(
        c.style.unwrap_or(fs_components_styles::StyleId::Admin),
    ))
}

/// The program window; the error is the exit code the run ends with (a fatal fetch: 3, the starter shows the standard frontend).
pub(crate) fn build(
    c: &Config,
    sources: &dyn Sources,
    places: &[PathBuf],
    program_style: &Arc<dyn StyleSource>,
) -> Result<Built, i32> {
    let locale = session_locale();
    let texts = words(&locale);
    // a layout problem shown in the window: a picture run still ends with the code of that error (ADR 0094 4)
    let mut shown: Option<HostError> = None;
    // a block whose module does not fit its form is locked with the codes of the match: a picture run ends with 3 as well
    let mut misfit = false;
    // a failed fetch has only the words of the command line
    let mut program = c.extends.clone();
    let mut switch = None;
    let (view, comp, records, clock) = match fetch(c, places) {
        Ok(Fetched {
            mut view,
            layout,
            program: loaded,
            ..
        }) => {
            program = loaded;
            let running = std::env::current_exe().unwrap_or_default();
            let opened =
                crate::open_described(c, &view, layout.as_ref(), &texts, &running, sources);
            // real or sample records (or a source that is not there) make "data sources are not connected in this version" untrue
            if opened.connected || opened.notice.is_some() || opened.records.is_sample() {
                view.providers_connected();
            }
            view.notices.extend(opened.notice);
            crate::settings_records::keep_actions(&mut view, &sources.window_settings_reach());
            switch = other_frontends(&mut view, c, (sources, places), &program);
            misfit = view.lock_misfits(opened.records.as_ref());
            // the lane list that cannot be used is said in the place (a slot lock), never left out silently
            crate::lanes::show_notices(&mut view, opened.records.as_ref());
            crate::unsaid::show_notices(&mut view, opened.records.as_ref());
            let blocks = Blocks::new(sources.components());
            view.components = blocks.components().clone();
            let comp = compose(&view, &blocks);
            (view, comp, opened.records, opened.clock)
        }
        // fatal: the starter falls back to the standard frontend and says why; the others are shown here
        Err(e) if e.fatal() => return Err(end(&e)),
        Err(e) => {
            eprintln!("fs-forms-run: {e}");
            shown = Some(e.clone());
            let none: Arc<dyn crate::records::Records> = Arc::new(crate::records::NoRecords);
            let system: Arc<dyn fs_kernel_types::Clock> = Arc::new(fs_kernel_types::SystemClock);
            (View::default(), failure(&e), none, system)
        }
    };
    // the settings open as a panel of this window (a second window of one process gets no style sheet, no keys, no scrolling)
    let mut panels = Arc::default();
    let settings = sources.settings_port().map(|port| {
        let place = PanelPlace::of_window(program_style.clone());
        panels = Arc::clone(&place.slot);
        let place = Arc::new(place);
        Arc::new(SettingsOpener::new(program, locale.clone(), port, place))
    });
    // the person's first day of the week (`fs.shell.week-start`) rides on the locale of the window; the date names read it from there
    let window_locale = crate::week_read::with_week_of(&locale, sources.look_settings().as_deref());
    let widget = match crate::window::window_hosted(
        &texts,
        &window_locale,
        &view,
        &comp,
        records,
        program_style.clone(),
        (
            clock,
            sources.dates(),
            settings,
            panels,
            switch,
            (
                sources.referenced_actions(),
                sources.secrets(),
                sources.look_settings(),
            ),
        ),
    ) {
        Ok((w, ..)) => w,
        Err(e) => {
            eprintln!("fs-forms-run: {e}");
            return Err(CODE_FAILURE);
        }
    };
    if let Some(page) = &c.page {
        widget.select(page);
    }
    Ok(Built {
        widget,
        shown,
        misfit,
    })
}
