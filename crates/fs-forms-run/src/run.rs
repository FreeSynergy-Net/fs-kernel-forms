//! Running a command (`run` gives an `ExitCode`, `run_code` the same code as a number): the exit codes of the host (ADR 0094 4: a fatal connection error ends with 3 and a message, the starter then
//! shows the standard frontend; a layout problem is shown in the window, never silently).
//!
//! Pattern: Facade over link, catalog, composition and window.

use std::path::PathBuf;
use std::process::ExitCode;

use fs_components_app::{WindowOptions, launch};

use crate::args::{Command, Config, HELP, parse};
use crate::blocks::Blocks;
use crate::compose::compose;
use crate::error::{EXIT_CONTRACT, HostError};
use crate::file::FileLink;
use crate::first_act::FirstAct;
use crate::first_window::{host, settle};
use crate::link::{LayoutLink, SocketLink};
use crate::panel_place::PanelPlace;
use crate::settings_open::SettingsOpener;
use crate::sources::{NoSources, Sources};
use crate::view::View;
use crate::window::failure;
use crate::words::{session_locale, words};
use fs_forms_layout::Layout;

/// The exit code for success, as a plain number.
const CODE_SUCCESS: i32 = 0;
/// The exit code for a failure that is not fatal for the starter.
const CODE_FAILURE: i32 = 1;
/// The exit code for a usage error (wrong words on the command line).
const CODE_USAGE: i32 = 2;
/// The contract code as a plain number (`EXIT_CONTRACT`).
const CODE_CONTRACT: i32 = EXIT_CONTRACT as i32;

/// Run the command line (the words after the program name) and return the exit code.
///
/// Same as [`run_code`], handed over as a process exit code (`ExitCode` has no accessor to read the number back).
#[must_use = "an ignored exit code would hide a failed run"]
pub fn run(args: &[String]) -> ExitCode {
    run_with(args, &NoSources)
}

/// [`run`] with the data sources the host offers (the starter gives the ones that connect the module services).
pub fn run_with(args: &[String], sources: &dyn Sources) -> ExitCode {
    ExitCode::from(u8::try_from(run_code_with(args, sources)).unwrap_or(1))
}

/// Run the command line and return the REAL exit code as a number: 0 success, 1 failure, 2 usage error, `EXIT_CONTRACT` (3)
/// for a fatal connection or contract error. For hosts that must act on the number (an update hook in the starter, ADR 0105).
#[must_use]
pub fn run_code(args: &[String]) -> i32 {
    run_code_with(args, &NoSources)
}

/// [`run_code`] with the data sources the host offers.
#[must_use]
pub fn run_code_with(args: &[String], sources: &dyn Sources) -> i32 {
    run_code_in(args, sources, &[])
}

/// [`run_code_with`] with the frontend places of the program ([`FileLink::with_frontend_places`]), read beside the
/// `--description` folder. They come from the host, never from the command line: the host has checked that they may be trusted.
#[must_use]
pub fn run_code_in(args: &[String], sources: &dyn Sources, frontend_places: &[PathBuf]) -> i32 {
    run_code_first(args, sources, frontend_places, None)
}

/// [`run_code_in`] with a first window: the form of a module (`first`) is shown in the one launch window BEFORE the window of the
/// program, which follows in the same window (see [`crate::FirstWindow`]). Given by the composition root only; no [`Sources`] method
/// carries it. A picture run (`--picture`) shows the program only. Closing the window while the form is shown ends the form as
/// `Cancelled` and the run ends; the Cancel button of the form is `Cancelled` and the program follows.
#[must_use]
pub fn run_code_with_first_act(
    args: &[String],
    sources: &dyn Sources,
    frontend_places: &[PathBuf],
    first: crate::FirstAct,
) -> i32 {
    run_code_first(args, sources, frontend_places, Some(first))
}

fn run_code_first(
    args: &[String],
    sources: &dyn Sources,
    frontend_places: &[PathBuf],
    first: Option<crate::FirstAct>,
) -> i32 {
    match parse(args) {
        Err(message) => {
            eprintln!("fs-forms-run: {message}\nTry `fs-forms-run --help`.");
            CODE_USAGE
        }
        Ok(Command::Version) => {
            println!("fs-forms-run {}", env!("CARGO_PKG_VERSION"));
            CODE_SUCCESS
        }
        Ok(Command::Help) => {
            println!("{HELP}");
            CODE_SUCCESS
        }
        Ok(Command::ListBlocks) => {
            for (block, why) in crate::blocks::not_built_list() {
                println!("{block}: {why}");
            }
            CODE_SUCCESS
        }
        Ok(Command::Check(c)) => match fetch(&c, frontend_places) {
            Ok(got) => {
                if let Some(line) = got.line {
                    println!("fs-forms-run: {line}");
                }
                println!(
                    "fs-forms-run: the description of the frontend {} is there",
                    got.view.frontend
                );
                CODE_SUCCESS
            }
            Err(e) => end(&e),
        },
        Ok(Command::Window(c)) => window(&c, sources, frontend_places, first),
    }
}

/// What a fetch brings: the view, the checked description it was made from (a description on disk; the socket gives none yet),
/// the line `frontend <id> from <file>` and the `AppStream` id of the program the window is for.
pub(crate) struct Fetched {
    pub(crate) view: View,
    pub(crate) layout: Option<Layout>,
    pub(crate) line: Option<String>,
    pub(crate) program: String,
}

pub(crate) fn fetch(c: &Config, frontend_places: &[PathBuf]) -> Result<Fetched, HostError> {
    if let Some(path) = &c.description {
        let lang = session_locale().primary().to_owned();
        let files = FileLink::new(path, lang).with_frontend_places(frontend_places.to_vec());
        let loaded = files.load(&c.extends, &c.frontend)?;
        let line = loaded.line();
        // `--extends` may be left out here; the loaded description always says which program it is for
        let program = loaded.layout.doc().key.extends.clone();
        return Ok(Fetched {
            view: loaded.view,
            layout: Some(loaded.layout),
            line: Some(line),
            program,
        });
    }
    let view = SocketLink::open(c.forms_socket.as_deref())?.resolve(&c.extends, &c.frontend)?;
    Ok(Fetched {
        view,
        layout: None,
        line: None,
        program: c.extends.clone(),
    })
}

fn end(e: &HostError) -> i32 {
    eprintln!("fs-forms-run: {e}");
    if e.fatal() {
        CODE_CONTRACT
    } else {
        CODE_FAILURE
    }
}

/// The switch of a window (the port of the host that can switch AND a program id that parses; asked once) and, made from it, the
/// lines "other frontend" of a window made from files: enabled only when there is a switch, else locked.
fn other_frontends(
    view: &mut View,
    c: &Config,
    (sources, places): (&dyn Sources, &[PathBuf]),
    program: &str,
) -> Option<std::sync::Arc<crate::open_with::Switch>> {
    let switch = crate::open_with::Switch::of(sources.open_with(), program);
    if let Some(root) = &c.description {
        let open = switch.is_some();
        crate::other_views::add(
            view,
            (root, places),
            (c.extends.as_str(), session_locale().primary()),
            open,
        );
    }
    switch
}

fn window(c: &Config, sources: &dyn Sources, places: &[PathBuf], first: Option<FirstAct>) -> i32 {
    // the input is read first: a file that cannot be played ends the run before anything is built or drawn
    let plan = match c.steps.as_deref().map(crate::steps::read).transpose() {
        Ok(plan) => plan,
        Err(message) => {
            eprintln!("fs-forms-run: {message}");
            return CODE_USAGE;
        }
    };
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
            let comp = compose(&view, &Blocks);
            (view, comp, opened.records, opened.clock)
        }
        // fatal: the starter falls back to the standard frontend and says why; the others are shown here
        Err(e) if e.fatal() => return end(&e),
        Err(e) => {
            eprintln!("fs-forms-run: {e}");
            shown = Some(e.clone());
            let none: std::sync::Arc<dyn crate::records::Records> =
                std::sync::Arc::new(crate::records::NoRecords);
            let system: std::sync::Arc<dyn crate::clock::Clock> =
                std::sync::Arc::new(crate::clock::SystemClock);
            (View::default(), failure(&e), none, system)
        }
    };
    // what the program was told (`--color-scheme`) goes ahead of the desktop; the window reads it at its start
    fs_components_render::use_color_scheme(c.scheme.map(crate::Appearance::scheme));
    // the style in use of the process: `StyleFollows` changes it when a setting does, the next drawing shows it
    let program_style = std::sync::Arc::new(crate::style::StyleInUse::start(
        c.style.unwrap_or(fs_components_styles::StyleId::Admin),
    ));
    // the settings open as a panel of this window (a second window of one process gets no style sheet, no keys, no scrolling)
    let mut panels = std::sync::Arc::default();
    let settings = sources.settings_port().map(|port| {
        let place = PanelPlace::of_window(&locale, program_style.clone());
        panels = std::sync::Arc::clone(&place.slot);
        let place = std::sync::Arc::new(place);
        std::sync::Arc::new(SettingsOpener::new(program, locale.clone(), port, place))
    });
    let widget = match crate::window::window_hosted(
        &texts,
        &locale,
        &view,
        &comp,
        records,
        program_style,
        (clock, sources.dates(), settings, panels, switch),
    ) {
        Ok((w, ..)) => w,
        Err(e) => {
            eprintln!("fs-forms-run: {e}");
            return CODE_FAILURE;
        }
    };
    if let Some(page) = &c.page {
        widget.select(page);
    }
    let (widget, sequence) = host(first, c.picture.is_none(), widget, words(&locale));
    let _follow = crate::LookFollow::of_window(c.picture.is_none(), sources, &widget);
    let done = match (&c.picture, &plan) {
        (Some((path, size)), Some(plan)) => {
            if let Err((message, code)) =
                crate::steps::play(&widget, plan, *size, path, CODE_USAGE, CODE_FAILURE)
            {
                eprintln!("fs-forms-run: {message}");
                return code;
            }
            Ok(())
        }
        (Some((path, (w, h))), None) => widget.picture(*w, *h, path),
        (None, _) => launch(WindowOptions::default(), widget),
    };
    settle(sequence.as_deref()); // closed during the form: `Cancelled`, the run ends
    match done {
        // the picture is written either way; the code says that the window showed an error
        Ok(()) if c.picture.is_some() && (shown.is_some() || misfit) => CODE_CONTRACT,
        Ok(()) => CODE_SUCCESS,
        Err(e) => {
            eprintln!("fs-forms-run: {e}");
            CODE_FAILURE
        }
    }
}
