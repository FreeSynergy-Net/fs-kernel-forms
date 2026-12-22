//! The `Edit` page of a module form (the shape of the form `me` of the person module: one required text field and a create command):
//! the window opens with its fields, an empty required field sends nothing, a confirm is one gate call with the field, a refusal is
//! shown and the form stays for another try, closing is `Cancelled` (or `Refused` after a refusal), and the first window of a run draws the same page.
//!
//! The test seam presses the Confirm button of the drawn dialog (`press_confirm`); what the person typed is the default the command
//! declares here (the inputs take no text without a running toolkit).
//!
//! Pattern: Specification (each behaviour of the page is one test).

mod host_common;
mod module_form_common;

use std::sync::Arc;

use fs_forms_run::{
    Blocks, Coded, DeclaredCommand, FakeModule, FirstAct, FirstWindow, FormMode, HoldCounts,
    HostWindows, Module, Modules, Outcome, ProgramMaker, Records, Repaint, Step, Surfaces,
    WindowId, WindowOwner,
};
use fs_kernel_types::ProviderName;
use host_common::{Files, Shown, Wakes, en};
use module_form_common::{Calls, Heard, me, module, request};

struct ByProvider(Arc<FakeModule>);
impl Modules for ByProvider {
    fn module(&self, _: &str) -> Result<Arc<dyn Module>, Coded> {
        Err(Coded::new("host-notice-module-not-installed"))
    }
    fn provider(&self, _: &ProviderName) -> Result<Arc<dyn Module>, Coded> {
        Ok(Arc::clone(&self.0) as Arc<dyn Module>)
    }
}

/// `me.create` asking the name, starting as `typed`.
fn me_with_name(typed: Option<&str>) -> DeclaredCommand {
    let mut name = fs_forms_run::param("name", true);
    name.default = typed.map(str::to_owned).into_iter().collect();
    fs_forms_run::declared("me.create", vec![name])
}

struct Setup {
    owner: HostWindows,
    shown: Arc<Shown>,
    writer: Arc<Calls>,
    heard: Arc<Heard>,
    id: WindowId,
}

fn setup(typed: Option<&str>, refuse: Option<&str>) -> Setup {
    let writer = Arc::new(Calls::default());
    *writer.refuse.lock().unwrap() = refuse.map(str::to_owned);
    let records: Arc<dyn Records> = module(me(), me_with_name(typed), Vec::new(), &writer);
    let module = FakeModule::new(
        Arc::new(HoldCounts::default()),
        Box::new(move |_| Arc::clone(&records)),
    );
    let shown = Arc::new(Shown::default());
    let owner = HostWindows::new(
        Arc::new(Blocks::standard()),
        en(),
        (
            Arc::new(Files),
            Arc::new(ByProvider(module)),
            Arc::clone(&shown) as Arc<dyn Surfaces>,
        ),
        Arc::new(Wakes::default()) as Arc<dyn Repaint>,
    );
    let heard = Arc::new(Heard::default());
    let id = owner
        .open_module_form(request(me().form, &heard))
        .expect("a form with fields is drawn")
        .id()
        .clone();
    Setup {
        owner,
        shown,
        writer,
        heard,
        id,
    }
}

fn windows(s: &Setup) -> usize {
    s.shown.widgets.lock().unwrap().len()
}

fn writes(s: &Setup) -> usize {
    s.writer.seen.lock().unwrap().len()
}

#[test]
fn a_form_with_fields_opens_a_window_with_an_editable_page() {
    let s = setup(None, None);
    assert_eq!(windows(&s), 1);
    let session = s.owner.module_form(&s.id).unwrap();
    let page = session.page();
    assert_eq!(page.mode, FormMode::Edit);
    assert!(page.rows.iter().any(|r| r.name == "name" && r.editable));
    assert!(session.undrawable().is_none());
    assert_eq!((writes(&s), s.heard.outcomes().len()), (0, 0));
}

#[test]
fn an_empty_required_field_sends_nothing_and_the_window_stays() {
    let s = setup(None, None);
    s.owner.press_confirm(&s.id);
    assert_eq!((writes(&s), windows(&s)), (0, 1));
    assert_eq!(s.heard.outcomes(), Vec::<Outcome>::new());
}

#[test]
fn a_confirm_is_one_gate_call_with_the_field_and_the_window_quits() {
    let s = setup(Some("Ann"), None);
    s.owner.press_confirm(&s.id);
    assert_eq!((writes(&s), windows(&s)), (1, 0));
    let call = s.writer.seen.lock().unwrap()[0].clone();
    assert_eq!(call.command, "me.create");
    assert_eq!(call.args, [("name".to_owned(), "Ann".to_owned())]);
    assert_eq!(s.heard.outcomes(), [Outcome::Confirmed]);
    assert!(s.owner.module_form(&s.id).is_none());
    s.owner.press_confirm(&s.id);
    assert_eq!((writes(&s), s.heard.outcomes().len()), (1, 1));
}

#[test]
fn a_refusal_is_shown_and_the_form_stays_open_for_another_try() {
    let s = setup(Some("Ann"), Some("person-me-exists"));
    s.owner.press_confirm(&s.id);
    let session = s.owner.module_form(&s.id).unwrap();
    let notice = session.page().notice.expect("the code is on the page");
    assert_eq!(notice.code, "person-me-exists");
    assert_eq!((windows(&s), s.heard.outcomes().len()), (1, 0));
    assert!(!session.ended());
    // the module says yes now (the name is free, or the service is up)
    *s.writer.refuse.lock().unwrap() = None;
    s.owner.press_confirm(&s.id);
    assert_eq!((writes(&s), windows(&s)), (2, 0));
    assert_eq!(s.heard.outcomes(), [Outcome::Confirmed]);
}

#[test]
fn closing_after_a_refusal_is_refused_with_the_last_code_once() {
    let s = setup(Some("Ann"), Some("person-service-down"));
    s.owner.press_confirm(&s.id);
    *s.writer.refuse.lock().unwrap() = Some("person-me-exists".to_owned());
    s.owner.press_confirm(&s.id);
    let last = s.owner.module_form(&s.id).unwrap().page().notice.unwrap();
    assert_eq!(last.code, "person-me-exists");
    s.owner.close(&s.id).unwrap();
    assert_eq!(s.heard.outcomes(), [Outcome::Refused(last)]);
    assert_eq!((writes(&s), windows(&s)), (2, 0));
}

#[test]
fn closing_is_cancelled_once_and_writes_nothing() {
    let s = setup(Some("Ann"), None);
    s.owner.close(&s.id).unwrap();
    assert_eq!(s.heard.outcomes(), [Outcome::Cancelled]);
    assert_eq!((writes(&s), windows(&s)), (0, 0));
}

/// The person closes the window with its X: the window goes without the app asking it to (the surfaces run `on_closed`).
#[test]
fn closing_the_window_itself_lets_the_connection_go() {
    let s = setup(Some("Ann"), None);
    assert_eq!(s.owner.records_alive(), 1);
    let app = s.shown.widgets.lock().unwrap()[0].1.clone();
    app.quit();
    drop(app);
    assert_eq!(s.heard.outcomes(), [Outcome::Cancelled]);
    assert_eq!((windows(&s), s.owner.records_alive()), (0, 0));
}

fn first(typed: Option<&str>) -> (FirstWindow, Arc<Calls>, Arc<Heard>) {
    let (writer, heard) = (Arc::new(Calls::default()), Arc::new(Heard::default()));
    let records: Arc<dyn Records> = module(me(), me_with_name(typed), Vec::new(), &writer);
    let seq = Arc::new(FirstAct::new(records, request(me().form, &heard)).begin());
    assert_eq!(seq.step(), Step::First, "a form with fields starts");
    let maker: Arc<dyn ProgramMaker> = Arc::new(|| Err(1));
    let window = FirstWindow::new(
        seq,
        maker,
        fs_forms_run::words(&fs_components_words::Locale::english()),
        Arc::new(Wakes::default()) as Arc<dyn Repaint>,
    )
    .expect("host");
    (window, writer, heard)
}

#[test]
fn the_first_window_of_a_run_confirms_the_fields_and_then_the_program_follows() {
    let (window, writer, heard) = first(Some("Ann"));
    window.press_confirm();
    assert_eq!(writer.seen.lock().unwrap().len(), 1);
    assert_eq!(heard.outcomes(), [Outcome::Confirmed]);
    assert_eq!(window.sequence().step(), Step::Program);
}

#[test]
fn the_first_window_cancels_and_an_empty_required_field_keeps_it_up() {
    let (window, writer, heard) = first(None);
    window.press_confirm();
    assert_eq!(window.sequence().step(), Step::First);
    assert_eq!(
        (writer.seen.lock().unwrap().len(), heard.outcomes().len()),
        (0, 0)
    );
    window.press_cancel();
    assert_eq!(heard.outcomes(), [Outcome::Cancelled]);
    assert_eq!(window.sequence().step(), Step::Program);
}

/// The page as the person sees it, as a picture (`FS_PICTURE_OUT` keeps it); skipped without a graphics adapter.
#[test]
#[cfg_attr(
    windows,
    ignore = "wgpu Validation Error on windows-2022 without a GPU adapter"
)]
fn the_page_with_its_fields_is_drawn() {
    let s = setup(None, None);
    let tmp = tempfile::tempdir().unwrap();
    let dir =
        std::env::var_os("FS_PICTURE_OUT").map_or_else(|| tmp.path().to_path_buf(), Into::into);
    let app = s.shown.widgets.lock().unwrap()[0].1.clone();
    match app.picture(640, 480, &dir.join("module-form-fields.png")) {
        Ok(()) => {}
        Err(e) => {
            let m = e.to_string().to_lowercase();
            assert!(m.contains("graphics") || m.contains("adapter"), "{m}");
        }
    }
}

/// The person clicks the field, types a name and clicks Confirm on the drawn page: the typed name is what the one call carries.
/// Skipped without a graphics adapter.
#[test]
#[cfg_attr(
    windows,
    ignore = "wgpu Validation Error on windows-2022 without a GPU adapter"
)]
fn typing_a_name_and_clicking_confirm_sends_exactly_it() {
    const ELEMENT: &str = "element-6066-11e4-a52e-4f735466cecf";
    let click = |id: &str| {
        format!(
            r#"{{"type":"pointerMove","origin":{{"{ELEMENT}":"{id}"}},"x":0,"y":0}},{{"type":"pointerDown","button":0}},{{"type":"pointerUp","button":0}}"#
        )
    };
    let pause = r#"{"type":"pause"}"#;
    let pauses = |n: usize| vec![pause; n].join(",");
    // the driver presses only (it cannot release a key)
    let keys: Vec<String> = "Bob"
        .chars()
        .map(|c| format!(r#"{{"type":"keyDown","value":"{c}"}}"#))
        .collect();
    let pointer = format!(
        "{},{},{}",
        click("module-form-f-name-0"),
        pauses(keys.len()),
        click("module-form-ok")
    );
    let text = format!(
        r#"{{"actions":[{{"type":"pointer","id":"mouse","parameters":{{"pointerType":"mouse"}},"actions":[{pointer}]}},{{"type":"key","id":"kb","actions":[{},{}]}}]}}"#,
        pauses(3),
        keys.join(",")
    );
    let plan = fs_components_app::replay::parse(&text).unwrap();
    let s = setup(None, None);
    let app = s.shown.widgets.lock().unwrap()[0].1.clone();
    let tmp = tempfile::tempdir().unwrap();
    let dir =
        std::env::var_os("FS_PICTURE_OUT").map_or_else(|| tmp.path().to_path_buf(), Into::into);
    match app.play(&plan, 640, 480, &dir.join("module-form-typed.png")) {
        Ok(()) => {}
        Err(e) => {
            let m = e.to_string().to_lowercase();
            assert!(m.contains("graphics") || m.contains("adapter"), "{m}");
            eprintln!("skipped: no graphics adapter ({m})");
            return;
        }
    }
    let calls = s.writer.seen.lock().unwrap().clone();
    assert_eq!(calls.len(), 1, "one click, one call");
    assert_eq!(calls[0].args, [("name".to_owned(), "Bob".to_owned())]);
    assert_eq!(s.heard.outcomes(), [Outcome::Confirmed]);
}
