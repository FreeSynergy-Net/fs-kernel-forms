//! The one question for sample data.
//!
//! Pattern: none (tests).

use std::sync::Mutex;

use super::*;
use crate::words::words;

/// Spy: says which question the host asked.
#[derive(Default)]
struct Spy(Mutex<Vec<&'static str>>);

impl Sources for Spy {
    fn connect(&self, _: &str, _: Option<&Path>, _: &Path) -> Result<Arc<dyn Records>, Coded> {
        self.0.lock().expect("lock").push("connect");
        Ok(Arc::new(NoRecords))
    }

    fn connect_sample(
        &self,
        wants: &[Want],
        _: &Described<'_>,
        _: Option<&Path>,
        _: &Path,
    ) -> Result<Arc<dyn Records>, Coded> {
        let n = wants.len();
        self.0
            .lock()
            .expect("lock")
            .push(if n == 1 { "sample-1" } else { "sample-n" });
        Ok(Arc::new(NoRecords))
    }
}

#[test]
fn with_sample_data_the_sources_are_asked_for_sample_and_never_for_real_data() {
    let texts = words(&fs_components_words::Locale::english());
    let view = View {
        sources: vec!["groups@>=0.1, <0.2".into()],
        ..View::default()
    };
    let c = Config {
        sample_data: true,
        ..Config::default()
    };
    let spy = Spy::default();
    let o = open(&c, &view, &Described::none(), &texts, Path::new("x"), &spy);
    assert_eq!(*spy.0.lock().expect("lock"), vec!["sample-1"]);
    assert!(o.notice.is_none() && !o.connected);
}

#[test]
fn a_host_without_sample_data_says_so_and_the_crate_makes_none_up() {
    let texts = words(&fs_components_words::Locale::english());
    let c = Config {
        sample_data: true,
        ..Config::default()
    };
    let o = open(
        &c,
        &View::default(),
        &Described::none(),
        &texts,
        Path::new("x"),
        &NoSources,
    );
    assert!(!o.records.is_sample() && !o.connected);
    let notice = o.notice.expect("a visible notice, not an empty window");
    assert_eq!(notice.code, "host-notice-source-unknown");
}

#[test]
fn without_the_flag_the_real_question_is_asked() {
    let texts = words(&fs_components_words::Locale::english());
    let view = View {
        sources: vec!["groups@>=0.1, <0.2".into()],
        ..View::default()
    };
    let spy = Spy::default();
    let o = open(
        &Config::default(),
        &view,
        &Described::none(),
        &texts,
        Path::new("x"),
        &spy,
    );
    assert_eq!(*spy.0.lock().expect("lock"), vec!["connect"]);
    assert!(o.connected);
}
