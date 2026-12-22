//! FA-1 wiring, headless: the host widget of a run with a first act: the content swap on `Sequence::step()`, the buttons, the quit of
//! the program, the styles joined once, and the LAZY program (K1): the maker is not called while the form is shown, once after it, and
//! sees what the host connected after the Confirm. Not proven here: the real `launch` loop (one window shows the form, then the program).

mod module_form_common;

use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use fs_components_app::{AppWidget, Element, Screen, Surface};
use fs_forms_run::{
    FirstAct, FirstWindow, FormOutcome, OpenModuleForm, Outcome, ProgramMaker, Records, Repaint,
    Step, WindowId,
};
use fs_kernel_types::{CheckedName, ProviderName};
use module_form_common::{Calls, Heard, PROVIDER, me, me_create_real, module};

const SHEET: &str = ".program-sheet-marker{color:red}";

struct Prog;
impl Surface for Prog {
    fn build(&self, _: f32, _: f32) -> Box<dyn Element> {
        Box::new(fs_components::blinc::layout::div::div())
    }
    fn styles(&self) -> String {
        SHEET.to_owned()
    }
}

fn program() -> AppWidget {
    AppWidget::new("program", vec![Screen::new("p", "p", Arc::new(Prog))]).unwrap()
}

#[derive(Default)]
struct Wakes(AtomicUsize);
impl Repaint for Wakes {
    fn wake(&self) {
        self.0.fetch_add(1, Ordering::SeqCst);
    }
}

/// The host connects its modules after the Confirm: this observer is that moment.
#[derive(Default)]
struct Connects {
    connected: Arc<AtomicBool>,
    inner: Heard,
}
impl FormOutcome for Connects {
    fn done(&self, id: &WindowId, outcome: Outcome) {
        if outcome == Outcome::Confirmed {
            self.connected.store(true, Ordering::SeqCst);
        }
        self.inner.done(id, outcome);
    }
}

/// The maker: counts its calls and records whether the records were connected at that moment.
struct Maker {
    calls: AtomicUsize,
    saw: Mutex<Vec<bool>>,
    connected: Arc<AtomicBool>,
    fail: Option<i32>,
    made: Mutex<Option<AppWidget>>,
}
impl ProgramMaker for Maker {
    fn make(&self) -> Result<AppWidget, i32> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        self.saw
            .lock()
            .unwrap()
            .push(self.connected.load(Ordering::SeqCst));
        let made = program();
        *self.made.lock().unwrap() = Some(made.clone());
        self.fail.map_or(Ok(made), Err)
    }
}

struct Set {
    window: FirstWindow,
    maker: Arc<Maker>,
    heard: Arc<Connects>,
    wakes: Arc<Wakes>,
    writer: Arc<Calls>,
}

fn set(refuse: Option<&str>, fail: Option<i32>) -> Set {
    let writer = Arc::new(Calls::default());
    *writer.refuse.lock().unwrap() = refuse.map(str::to_owned);
    let records: Arc<dyn Records> = module(me(), me_create_real(), Vec::new(), &writer);
    let heard = Arc::new(Connects::default());
    let req = OpenModuleForm::new(
        ProviderName::parse(PROVIDER).unwrap(),
        me().form,
        Arc::clone(&heard) as Arc<dyn FormOutcome>,
    );
    let seq = Arc::new(FirstAct::new(records, req).begin());
    let maker = Arc::new(Maker {
        calls: AtomicUsize::new(0),
        saw: Mutex::default(),
        connected: Arc::clone(&heard.connected),
        fail,
        made: Mutex::default(),
    });
    let wakes = Arc::new(Wakes::default());
    let texts = fs_forms_run::words(&fs_components_words::Locale::english());
    let window = FirstWindow::new(
        seq,
        Arc::clone(&maker) as Arc<dyn ProgramMaker>,
        texts,
        Arc::clone(&wakes) as Arc<dyn Repaint>,
    )
    .expect("host");
    Set {
        window,
        maker,
        heard,
        wakes,
        writer,
    }
}

/// Draws the host as a picture (the headless build of its surface); false without a graphics adapter.
fn draw(s: &Set, name: &str) -> bool {
    let path = std::env::temp_dir().join(format!("fa1-{}-{name}.png", std::process::id()));
    let ok = s.window.widget().picture(400, 300, &path).is_ok();
    let _ = std::fs::remove_file(path);
    ok
}

#[test]
fn the_form_is_first_and_cancel_tells_cancelled_once_then_the_program_follows() {
    let s = set(None, None);
    assert_eq!(s.window.sequence().step(), Step::First);
    s.window.press_cancel();
    s.window.press_cancel();
    assert_eq!(s.window.sequence().step(), Step::Program);
    assert_eq!(s.heard.inner.outcomes(), vec![Outcome::Cancelled]);
    assert!(
        s.wakes.0.load(Ordering::SeqCst) >= 1,
        "the window is woken to swap"
    );
    assert!(s.writer.seen.lock().unwrap().is_empty());
}

#[test]
fn confirm_writes_once_and_the_program_follows() {
    let s = set(None, None);
    s.window.press_confirm();
    assert_eq!(s.window.sequence().step(), Step::Program);
    assert_eq!(s.heard.inner.outcomes(), vec![Outcome::Confirmed]);
    assert_eq!(s.writer.seen.lock().unwrap().len(), 1);
}

#[test]
fn a_refusal_stays_in_the_form_until_cancel() {
    let s = set(Some("denied"), None);
    s.window.press_confirm();
    assert_eq!(s.window.sequence().step(), Step::First);
    assert!(
        s.wakes.0.load(Ordering::SeqCst) >= 1,
        "woken to show the notice"
    );
    s.window.press_cancel();
    assert_eq!(s.window.sequence().step(), Step::Program);
    assert!(matches!(
        s.heard.inner.outcomes().as_slice(),
        [Outcome::Refused(_)]
    ));
}

#[test]
#[cfg_attr(
    windows,
    ignore = "wgpu Validation Error on windows-2022 without a GPU adapter"
)]
fn closing_the_launch_window_during_the_form_is_cancelled_and_makes_no_program() {
    // what `run` does after `launch` returned while the step is still First
    let s = set(None, None);
    assert!(draw(&s, "form"));
    s.window.sequence().window_closed();
    assert_eq!(s.heard.inner.outcomes(), vec![Outcome::Cancelled]);
    assert_eq!(s.maker.calls.load(Ordering::SeqCst), 0);
}

#[test]
#[cfg_attr(
    windows,
    ignore = "wgpu Validation Error on windows-2022 without a GPU adapter"
)]
fn k1_the_program_is_made_after_the_confirm_once_and_sees_the_late_records() {
    let s = set(None, None);
    if !draw(&s, "form") {
        eprintln!("no graphics adapter: lazy build not drawn");
        return;
    }
    assert_eq!(
        s.maker.calls.load(Ordering::SeqCst),
        0,
        "not while the form is shown"
    );
    s.window.press_confirm();
    assert_eq!(
        s.maker.calls.load(Ordering::SeqCst),
        0,
        "not at the button either, only when drawn"
    );
    draw(&s, "program1");
    draw(&s, "program2");
    assert_eq!(s.maker.calls.load(Ordering::SeqCst), 1, "once");
    assert_eq!(
        *s.maker.saw.lock().unwrap(),
        vec![true],
        "read after the modules were connected"
    );
}

#[test]
#[cfg_attr(
    windows,
    ignore = "wgpu Validation Error on windows-2022 without a GPU adapter"
)]
fn a_cancelled_form_also_makes_the_program_once() {
    let s = set(None, None);
    if !draw(&s, "form") {
        return;
    }
    s.window.press_cancel();
    draw(&s, "p1");
    draw(&s, "p2");
    assert_eq!(s.maker.calls.load(Ordering::SeqCst), 1);
    assert_eq!(
        *s.maker.saw.lock().unwrap(),
        vec![false],
        "no confirm: nothing was connected"
    );
}

#[test]
#[cfg_attr(
    windows,
    ignore = "wgpu Validation Error on windows-2022 without a GPU adapter"
)]
fn a_maker_that_fails_closes_the_window_and_gives_its_exit_code() {
    let s = set(None, Some(3));
    let closed = Arc::new(AtomicUsize::new(0));
    let c = Arc::clone(&closed);
    s.window.widget().set_quit(move || {
        c.fetch_add(1, Ordering::SeqCst);
    });
    if !draw(&s, "form") {
        return;
    }
    s.window.press_cancel();
    draw(&s, "p1");
    draw(&s, "p2");
    assert_eq!(s.window.failure(), Some(3));
    assert_eq!(
        closed.load(Ordering::SeqCst),
        1,
        "the window is asked to close once"
    );
    assert_eq!(s.maker.calls.load(Ordering::SeqCst), 1, "no second try");
}

#[test]
#[cfg_attr(
    windows,
    ignore = "wgpu Validation Error on windows-2022 without a GPU adapter"
)]
fn the_quit_of_the_program_closes_the_host_window_and_the_styles_are_joined_once() {
    let s = set(None, None);
    let closed = Arc::new(AtomicUsize::new(0));
    let c = Arc::clone(&closed);
    s.window.widget().set_quit(move || {
        c.fetch_add(1, Ordering::SeqCst);
    });
    if !draw(&s, "form") {
        return;
    }
    s.window.press_cancel();
    draw(&s, "program");
    let sheet = s.window.widget().styles();
    assert_eq!(
        sheet.matches(SHEET).count(),
        1,
        "the program sheet once, joined at the swap"
    );
    assert_eq!(
        sheet.matches(fs_components_widgets::states::STYLES).count(),
        1
    );
    // the program's own quit reaches the host
    let own = s.maker.made.lock().unwrap().clone().expect("made");
    assert_eq!(closed.load(Ordering::SeqCst), 0);
    assert!(own.quit(), "the program has a way to quit");
    assert_eq!(closed.load(Ordering::SeqCst), 1);
}
