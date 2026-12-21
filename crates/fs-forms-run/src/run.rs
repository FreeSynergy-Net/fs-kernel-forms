//! Running a command (`run` gives an `ExitCode`, `run_code` the same code as a number): the exit codes of the host (ADR 0094 4: a fatal connection error ends with 3 and a message, the starter then
//! shows the standard frontend; a layout problem is shown in the window, never silently).
//!
//! Pattern: Facade over link, catalog, composition and window.

use std::path::PathBuf;
use std::process::ExitCode;
use std::sync::Arc;

use fs_components_app::{WindowOptions, launch};

use crate::args::{Command, Config, HELP, parse};
use crate::error::{EXIT_CONTRACT, HostError};
use crate::file::FileLink;
use crate::link::{LayoutLink, SocketLink};
use crate::program_build::{Built, build, look};
use crate::sources::{NoSources, Sources};
use crate::view::View;
use crate::words::session_locale;
use fs_forms_layout::Layout;

/// The exit code for success, as a plain number.
pub(crate) const CODE_SUCCESS: i32 = 0;
/// The exit code for a failure that is not fatal for the starter.
pub(crate) const CODE_FAILURE: i32 = 1;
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
    run_in_window(args, sources, frontend_places)
}

/// [`run_code_in`] with a first window: the form of a module (`first`) is shown in the one launch window BEFORE the window of the
/// program, which is made and follows in the same window only when the form is done (see [`crate::FirstWindow`]), so its records are
/// opened after the host started the modules. Given by the composition root only; no [`Sources`] method carries it. `sources` is
/// shared (the program is made later, inside the window). A picture run (`--picture`) shows the program only. Closing the window
/// while the form is shown ends the form as `Cancelled` and the run ends; the Cancel button is `Cancelled` and the program follows.
#[must_use]
pub fn run_code_with_first_act(
    args: &[String],
    sources: Arc<dyn Sources>,
    frontend_places: &[PathBuf],
    first: crate::FirstAct,
) -> i32 {
    match parse(args) {
        Ok(Command::Window(c)) if c.picture.is_none() => {
            crate::first_run::run(&c, sources, frontend_places, first)
        }
        _ => run_code_in(args, &*sources, frontend_places),
    }
}

fn run_in_window(args: &[String], sources: &dyn Sources, frontend_places: &[PathBuf]) -> i32 {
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
            for (block, why) in
                crate::blocks::not_built_list(&crate::Blocks::new(sources.components()))
            {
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
        Ok(Command::Window(c)) => window(&c, sources, frontend_places),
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

pub(crate) fn end(e: &HostError) -> i32 {
    eprintln!("fs-forms-run: {e}");
    if e.fatal() {
        CODE_CONTRACT
    } else {
        CODE_FAILURE
    }
}

/// The switch of a window (the port of the host that can switch AND a program id that parses; asked once) and, made from it, the
/// lines "other frontend" of a window made from files: enabled only when there is a switch, else locked.
pub(crate) fn other_frontends(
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

pub(crate) fn window(c: &Config, sources: &dyn Sources, places: &[PathBuf]) -> i32 {
    // the input is read first: a file that cannot be played ends the run before anything is built or drawn
    let plan = match c.steps.as_deref().map(crate::steps::read).transpose() {
        Ok(plan) => plan,
        Err(message) => {
            eprintln!("fs-forms-run: {message}");
            return CODE_USAGE;
        }
    };
    let program_style = look(c);
    let Built {
        widget,
        shown,
        misfit,
    } = match build(c, sources, places, &program_style) {
        Ok(built) => built,
        Err(code) => return code,
    };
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
