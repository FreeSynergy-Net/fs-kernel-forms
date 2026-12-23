//! The view switch drawn: the window of `fixtures/tabs/views-tabs.toml` opened with each start view (the setting `program.tasks.start-view`
//! named by `active`), in the preset style and in `apple`. Where the machine has no graphics adapter the test says so and ends green
//! (`FS_PICTURE_OUT=<dir>` keeps the pictures). The choice of the child itself is pinned without pixels in `frame_run/start_tests.rs`.
//!
//! Pattern: none (tests; a `Sources` with the settings of the program and sample data).

mod sample_source;

use std::path::Path;
use std::sync::Arc;

use fs_forms_run::{Coded, Records, Sources, Want, run_code_with};
use fs_forms_testdata::SourceSpec;
use fs_settings::{
    Catalog, Declaration, GroupId, Kind, MemoryStore, NoSystem, Place, ProgramName, Raw, Scope,
    SettingKey, Settings, SettingsStore, Value,
};
use sample_source::records_of;

mod support;
use support::out_dir;

const TEXT: &str = include_str!("fixtures/tabs/views-tabs.toml");
const WISH: &str = include_str!("fixtures/tabs/views-wish.toml");
const KEY: &str = "program.tasks.start-view";

/// The settings of the program `tasks` with the start view `stored`.
fn settings(stored: &str) -> Arc<Settings> {
    let store = MemoryStore::new();
    let name = ProgramName::new("tasks").expect("program");
    let key = SettingKey::parse(KEY).expect("key");
    store
        .write(
            &Scope::Program(name.clone()),
            Place::Profile,
            0,
            &key,
            Some(&Raw::Str(stored.into())),
        )
        .expect("stored");
    let declared = Declaration::new(
        key,
        Kind::Choice {
            keys: vec!["board".into(), "table".into()],
        },
        Value::Choice("board".into()),
        GroupId::new("look").expect("group"),
    );
    Arc::new(Settings::open(
        name,
        Catalog::of(vec![declared]).expect("catalog"),
        Arc::new(store),
        Arc::new(NoSystem),
    ))
}

/// A host with sample data and the settings of its program.
struct Tasks(Arc<Settings>);

impl Sources for Tasks {
    fn connect(&self, _: &str, _: Option<&Path>, _: &Path) -> Result<Arc<dyn Records>, Coded> {
        Ok(records_of(
            SourceSpec::from_wish_text(WISH).expect("the wish reads"),
        ))
    }

    fn connect_wanted(
        &self,
        _: &[Want],
        socket: Option<&Path>,
        running: &Path,
    ) -> Result<Arc<dyn Records>, Coded> {
        self.connect("", socket, running)
    }

    fn look_settings(&self) -> Option<Arc<Settings>> {
        Some(self.0.clone())
    }
}

#[test]
#[cfg_attr(
    windows,
    ignore = "wgpu Validation Error on windows-2022 without a GPU adapter"
)]
fn the_window_opens_on_each_start_view_in_two_styles() {
    let (_keep, dir) = out_dir();
    let work = tempfile::tempdir().unwrap();
    let description = work.path().join("board.toml");
    std::fs::write(
        &description,
        TEXT.replace(
            "set = { position",
            "set = { active = { setting = \"program.tasks.start-view\" }, position",
        ),
    )
    .unwrap();
    for style in ["admin", "apple"] {
        let mut pictures = Vec::new();
        for view in ["board", "table"] {
            let png = dir.join(format!("views-start-{view}-{style}.png"));
            let args: Vec<String> = [
                "--description",
                description.to_str().unwrap(),
                "--style",
                style,
                "--picture",
                png.to_str().unwrap(),
            ]
            .iter()
            .map(|s| (*s).to_owned())
            .collect();
            let code = run_code_with(&args, &Tasks(settings(view)));
            let Ok(bytes) = std::fs::read(&png) else {
                eprintln!("skipped: no picture (no graphics adapter?), code {code}");
                return;
            };
            assert_eq!(code, 0, "{view} in {style}");
            pictures.push(bytes);
        }
        assert_ne!(
            pictures[0], pictures[1],
            "the two start views draw differently in {style}"
        );
    }
}
