//! The run with a first act: the one launch window is the host window ([`FirstWindow`]); the program is made by [`Program`] when the form
//! is done, so its records are opened after the host started the modules (never captured before the form).
//!
//! Pattern: Factory (`Program` is the [`ProgramMaker`] of the program widget) behind the Facade `run`.

use std::path::PathBuf;
use std::sync::Arc;

use fs_components_app::{AppWidget, WindowOptions, launch};

use crate::args::Config;
use crate::first_act::{FirstAct, Step};
use crate::first_window::{FirstWindow, ProgramMaker};
use crate::look_follow::LookFollow;
use crate::program_build::{build, look};
use crate::repaint::BlincRepaint;
use crate::run::{CODE_FAILURE, CODE_SUCCESS, window};
use crate::sources::Sources;
use crate::style::StyleSource;
use crate::words::{session_locale, words};

/// Makes the program window of the run, when asked.
struct Program {
    config: Config,
    sources: Arc<dyn Sources>,
    places: Vec<PathBuf>,
    style: Arc<dyn StyleSource>,
}

impl ProgramMaker for Program {
    fn make(&self) -> Result<AppWidget, i32> {
        build(&self.config, &*self.sources, &self.places, &self.style).map(|b| b.widget)
    }

    fn follow(&self, host: &AppWidget) -> Option<LookFollow> {
        LookFollow::of_window(true, &*self.sources, host)
    }
}

/// Runs the form first, then the program, in one window; the exit code of the run.
pub(crate) fn run(
    c: &Config,
    sources: Arc<dyn Sources>,
    places: &[PathBuf],
    first: FirstAct,
) -> i32 {
    let seq = Arc::new(first.begin());
    if seq.step() == Step::Program {
        return window(c, &*sources, places); // the form could not start; the observer heard `Refused`
    }
    let maker = Program {
        config: c.clone(),
        sources,
        places: places.to_vec(),
        style: look(c),
    };
    let texts = words(&session_locale());
    let repaint = Arc::new(BlincRepaint);
    let host = match FirstWindow::new(Arc::clone(&seq), Arc::new(maker), texts, repaint) {
        Ok(host) => host,
        Err(e) => {
            eprintln!("fs-forms-run: {e}");
            seq.window_closed();
            return CODE_FAILURE;
        }
    };
    let done = launch(WindowOptions::default(), host.widget().clone());
    seq.window_closed(); // closed during the form: `Cancelled`, the run ends; after the swap it changes nothing
    if let Err(e) = done {
        eprintln!("fs-forms-run: {e}");
        return CODE_FAILURE;
    }
    host.failure().unwrap_or(CODE_SUCCESS)
}
