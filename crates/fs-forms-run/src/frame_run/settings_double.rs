//! A real `Settings` of the program `tasks` on a store of the memory that counts every write and refuses it: what the tests of the start
//! child open the frame with, and prove that nothing is written.
//!
//! Pattern: Fake Object (a decorator over `MemoryStore`).

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use fs_kernel_types::coded::Coded as KernelCoded;
use fs_settings::{
    Catalog, Declaration, GroupId, Health, IndexFn, Instance, Kind, KnownRules, MemoryStore,
    NoSystem, Place, ProfileSet, ProgramName, ProgramRules, Raw, Scope, SettingCode, SettingKey,
    Settings, SettingsStore, Snapshot, Stamp, Value,
};

/// The key of the start view.
pub(super) const KEY: &str = "program.tasks.start-view";

/// A store of the memory that counts every write and refuses it: a switch of the view must never reach it.
pub(super) struct Counting {
    pub(super) inner: MemoryStore,
    pub(super) writes: AtomicUsize,
}

impl Counting {
    fn refuse(&self) -> KernelCoded<SettingCode> {
        self.writes.fetch_add(1, Ordering::SeqCst);
        KernelCoded::new(SettingCode::WriteFailed)
    }
}

impl SettingsStore for Counting {
    fn stamp(&self) -> Stamp {
        self.inner.stamp()
    }
    fn health(&self) -> Health {
        self.inner.health()
    }
    fn instance(&self) -> Instance {
        self.inner.instance()
    }
    fn program_rules(&self) -> ProgramRules {
        self.inner.program_rules()
    }
    fn known_rules(&self) -> KnownRules {
        self.inner.known_rules()
    }
    fn profile(&self, scope: &Scope, place: Place, profile: u64) -> Snapshot {
        self.inner.profile(scope, place, profile)
    }
    fn write(
        &self,
        _: &Scope,
        _: Place,
        _: u64,
        _: &SettingKey,
        _: Option<&Raw>,
    ) -> Result<(), KernelCoded<SettingCode>> {
        Err(self.refuse())
    }
    fn clear(&self, _: &Scope, _: u64) -> Result<(), KernelCoded<SettingCode>> {
        Err(self.refuse())
    }
    fn index(&self) -> (ProfileSet<u64>, Vec<KernelCoded<SettingCode>>) {
        self.inner.index()
    }
    fn update_index(
        &self,
        _: &mut IndexFn<'_>,
    ) -> Result<ProfileSet<u64>, KernelCoded<SettingCode>> {
        Err(self.refuse())
    }
}

pub(super) struct Program {
    pub(super) settings: Arc<Settings>,
    pub(super) store: Arc<Counting>,
}

/// The settings of the program `tasks` with the setting `start-view` of the kind `kind`, default `board`, and `stored` as the value the person
/// saved (put into the memory under the counting wrapper, so the counter stays at zero).
pub(super) fn program(kind: Kind, stored: Option<&str>) -> Program {
    let inner = MemoryStore::new();
    let name = ProgramName::new("tasks").expect("program");
    let key = SettingKey::parse(KEY).expect("key");
    if let Some(raw) = stored {
        inner
            .write(
                &Scope::Program(name.clone()),
                Place::Profile,
                0,
                &key,
                Some(&Raw::Str(raw.into())),
            )
            .expect("stored");
    }
    let default = match &kind {
        Kind::Text { .. } => Value::Text("board".into()),
        _ => Value::Choice("board".into()),
    };
    let declared = Declaration::new(key, kind, default, GroupId::new("look").expect("group"));
    let store = Arc::new(Counting {
        inner,
        writes: AtomicUsize::new(0),
    });
    let settings = Arc::new(Settings::open(
        name,
        Catalog::of(vec![declared]).expect("catalog"),
        store.clone(),
        Arc::new(NoSystem),
    ));
    Program { settings, store }
}
