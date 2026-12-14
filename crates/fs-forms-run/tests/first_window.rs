//! FA-1 wiring: the host widget of a run with a first act, headless: the content swap on `Sequence::step()`, the buttons, the quit
//! of the program, the styles joined once. Not proven here: the real `launch` loop (one window shows the form, then the program).

mod module_form_common;

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use fs_components_app::{AppWidget, Element, Screen, Surface};
use fs_forms_run::{FirstAct, FirstWindow, Outcome, Records, Repaint, Step};
use module_form_common::{Calls, Heard, me, me_create_real, module, request};

const SHEET: &str = ".program-sheet-marker{color:red}";

struct Prog(Arc<AtomicUsize>);
impl Surface for Prog {
    fn build(&self, _: f32, _: f32) -> Box<dyn Element> {
        self.0.fetch_add(1, Ordering::SeqCst);
        Box::new(fs_components::blinc::layout::div::div())
    }
    fn styles(&self) -> String {
        SHEET.to_owned()
    }
}

#[derive(Default)]
struct Wakes(AtomicUsize);
impl Repaint for Wakes {
    fn wake(&self) {
        self.0.fetch_add(1, Ordering::SeqCst);
    }
}

struct Set {
    window: FirstWindow,
    program: AppWidget,
    heard: Arc<Heard>,
    wakes: Arc<Wakes>,
    writer: Arc<Calls>,
}

fn set(refuse: Option<&str>) -> Set {
    let writer = Arc::new(Calls::default());
    *writer.refuse.lock().unwrap() = refuse.map(str::to_owned);
    let records: Arc<dyn Records> = module(me(), me_create_real(), Vec::new(), &writer);
    let heard = Arc::new(Heard::default());
    let seq = Arc::new(FirstAct::new(records, request(me().form, &heard)).begin());
    let program = AppWidget::new(
        "program",
        vec![Screen::new("p", "p", Arc::new(Prog(Arc::default())))],
    )
    .unwrap();
    let wakes = Arc::new(Wakes::default());
    let texts = fs_forms_run::words(&fs_components_words::Locale::english());
    let window = FirstWindow::new(seq, &program, texts, Arc::clone(&wakes) as Arc<dyn Repaint>)
        .expect("host");
    Set {
        window,
        program,
        heard,
        wakes,
        writer,
    }
}

#[test]
fn the_form_is_first_and_cancel_tells_cancelled_once_then_the_program_follows() {
    let s = set(None);
    assert_eq!(s.window.sequence().step(), Step::First);
    s.window.press_cancel();
    s.window.press_cancel();
    assert_eq!(s.window.sequence().step(), Step::Program);
    assert_eq!(s.heard.outcomes(), vec![Outcome::Cancelled]);
    assert!(
        s.wakes.0.load(Ordering::SeqCst) >= 1,
        "the window is woken to swap"
    );
    assert!(s.writer.seen.lock().unwrap().is_empty());
}

#[test]
fn confirm_writes_once_and_the_program_follows() {
    let s = set(None);
    s.window.press_confirm();
    assert_eq!(s.window.sequence().step(), Step::Program);
    assert_eq!(s.heard.outcomes(), vec![Outcome::Confirmed]);
    assert_eq!(s.writer.seen.lock().unwrap().len(), 1);
}

#[test]
fn a_refusal_stays_in_the_form_until_cancel() {
    let s = set(Some("denied"));
    s.window.press_confirm();
    assert_eq!(s.window.sequence().step(), Step::First);
    assert!(
        s.wakes.0.load(Ordering::SeqCst) >= 1,
        "woken to show the notice"
    );
    s.window.press_cancel();
    assert_eq!(s.window.sequence().step(), Step::Program);
    assert!(matches!(
        s.heard.outcomes().as_slice(),
        [Outcome::Refused(_)]
    ));
}

#[test]
fn closing_the_launch_window_during_the_form_is_cancelled() {
    // what `run` does after `launch` returned while the step is still First
    let s = set(None);
    s.window.sequence().window_closed();
    assert_eq!(s.heard.outcomes(), vec![Outcome::Cancelled]);
}

#[test]
fn the_quit_of_the_program_closes_the_host_window_and_the_styles_are_joined_once() {
    let s = set(None);
    let closed = Arc::new(Mutex::new(0));
    let c = Arc::clone(&closed);
    s.window.widget().set_quit(move || *c.lock().unwrap() += 1);
    assert!(s.program.quit(), "the program has a way to quit");
    assert_eq!(*closed.lock().unwrap(), 1);
    let sheet = s.window.widget().styles();
    assert_eq!(sheet.matches(SHEET).count(), 1, "the program sheet once");
    assert_eq!(
        sheet.matches(fs_components_widgets::states::STYLES).count(),
        1,
        "the shell and state sheets once"
    );
}

#[test]
fn the_surface_builds_the_form_first_and_the_program_after_the_swap() {
    // a picture is the headless build of the shell; without a graphics adapter it cannot be drawn and the test says so
    let s = set(None);
    let dir = std::env::temp_dir().join(format!("fa1-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let (a, b) = (dir.join("form.png"), dir.join("program.png"));
    if s.window.widget().picture(400, 300, &a).is_err() {
        eprintln!("no graphics adapter: picture skipped");
        return;
    }
    s.window.press_cancel();
    s.window
        .widget()
        .picture(400, 300, &b)
        .expect("program picture");
    assert_ne!(
        std::fs::read(&a).unwrap(),
        std::fs::read(&b).unwrap(),
        "the content swapped"
    );
    let _ = std::fs::remove_dir_all(&dir);
}
