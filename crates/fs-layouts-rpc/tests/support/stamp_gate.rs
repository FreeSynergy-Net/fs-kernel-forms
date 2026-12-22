//! TEST ONLY: a store whose `stamp` can be made to fail (a store that cannot say its stamp); every other call is the inner store's.
#![allow(dead_code)]

use fs_forms_layout::*;
use fs_kernel_types::ObjectId;
use fs_kernel_types::coded::Coded;

/// The second field makes `stamp` fail (a store that cannot say its stamp).
pub struct StampGate<S>(pub S, pub std::sync::Arc<std::sync::atomic::AtomicBool>);

impl<S: LayoutRead> LayoutRead for StampGate<S> {
    fn stamp(&self) -> Pending<'_, Stamp> {
        if self.1.load(std::sync::atomic::Ordering::SeqCst) {
            return Box::pin(std::future::ready(Err(
                Coded::new(LayoutCode::StoreBusy).with_text("file", "test")
            )));
        }
        self.0.stamp()
    }
    fn health(&self) -> Pending<'_, Health> {
        self.0.health()
    }
    fn list<'a>(
        &'a self,
        f: &'a LayoutFilter,
        after: Option<&'a LayoutId>,
        size: u32,
    ) -> Pending<'a, Page<Summary>> {
        self.0.list(f, after, size)
    }
    fn original<'a>(&'a self, id: &'a LayoutId) -> Pending<'a, Option<(Layout, Summary)>> {
        self.0.original(id)
    }
    fn resolve<'a>(&'a self, key: &'a FrontendKey) -> Pending<'a, Option<Resolved>> {
        self.0.resolve(key)
    }
    fn overlays<'a>(&'a self, layout: &'a LayoutId) -> Pending<'a, Vec<Overlay>> {
        self.0.overlays(layout)
    }
    fn overlay<'a>(&'a self, id: &'a OverlayId) -> Pending<'a, Option<Overlay>> {
        self.0.overlay(id)
    }
    fn conflicts<'a>(
        &'a self,
        layout: Option<&'a LayoutId>,
        open_only: bool,
    ) -> Pending<'a, Vec<Conflict>> {
        self.0.conflicts(layout, open_only)
    }
    fn log<'a>(&'a self, after: Option<&'a ObjectId>, size: u32) -> Pending<'a, Vec<LogEntry>> {
        self.0.log(after, size)
    }
}

impl<S: LayoutWrite> LayoutWrite for StampGate<S> {
    fn create<'a>(&'a self, doc: LayoutDoc, who: &'a Who) -> Pending<'a, Report> {
        self.0.create(doc, who)
    }
    fn import<'a>(&'a self, doc: LayoutDoc, mode: Mode, who: &'a Who) -> Pending<'a, Report> {
        self.0.import(doc, mode, who)
    }
    fn save<'a>(
        &'a self,
        id: &'a LayoutId,
        expected: Rev,
        doc: LayoutDoc,
        who: &'a Who,
    ) -> Pending<'a, Report> {
        self.0.save(id, expected, doc, who)
    }
    fn delete<'a>(&'a self, id: &'a LayoutId, expected: Rev, who: &'a Who) -> Pending<'a, ()> {
        self.0.delete(id, expected, who)
    }
}

impl<S: PackageLayouts> PackageLayouts for StampGate<S> {
    fn install<'a>(
        &'a self,
        doc: LayoutDoc,
        package: &'a PackageRef,
        mode: Mode,
        who: &'a Who,
    ) -> Pending<'a, Report> {
        self.0.install(doc, package, mode, who)
    }
    fn uninstall<'a>(&'a self, package: &'a str, who: &'a Who) -> Pending<'a, Vec<Report>> {
        self.0.uninstall(package, who)
    }
}

impl<S: OverlayWrite> OverlayWrite for StampGate<S> {
    fn create_overlay<'a>(
        &'a self,
        layout: &'a LayoutId,
        lang: Option<&'a str>,
        title: Option<&'a str>,
        who: &'a Who,
    ) -> Pending<'a, OverlayId> {
        self.0.create_overlay(layout, lang, title, who)
    }
    fn replace_ops<'a>(
        &'a self,
        id: &'a OverlayId,
        expected: Rev,
        ops: Vec<OpKind>,
        who: &'a Who,
    ) -> Pending<'a, Report> {
        self.0.replace_ops(id, expected, ops, who)
    }
    fn set_state<'a>(
        &'a self,
        id: &'a OverlayId,
        expected: Rev,
        on: bool,
        who: &'a Who,
    ) -> Pending<'a, Rev> {
        self.0.set_state(id, expected, on, who)
    }
    fn delete_overlay<'a>(
        &'a self,
        id: &'a OverlayId,
        expected: Rev,
        who: &'a Who,
    ) -> Pending<'a, ()> {
        self.0.delete_overlay(id, expected, who)
    }
    fn import_overlay<'a>(
        &'a self,
        doc: OverlayDoc,
        mode: Mode,
        who: &'a Who,
    ) -> Pending<'a, Report> {
        self.0.import_overlay(doc, mode, who)
    }
    fn resolve_conflict<'a>(
        &'a self,
        id: &'a OverlayId,
        seq: u32,
        base: &'a str,
        how: Resolution,
        who: &'a Who,
    ) -> Pending<'a, Rev> {
        self.0.resolve_conflict(id, seq, base, how, who)
    }
}

impl<S: LayoutAdmin> LayoutAdmin for StampGate<S> {
    fn lock<'a>(
        &'a self,
        layout: &'a LayoutId,
        elem: Option<&'a ElemRef>,
        reason: &'a str,
        who: &'a Who,
    ) -> Pending<'a, bool> {
        self.0.lock(layout, elem, reason, who)
    }
    fn unlock<'a>(
        &'a self,
        layout: &'a LayoutId,
        elem: Option<&'a ElemRef>,
        reason: &'a str,
        who: &'a Who,
    ) -> Pending<'a, bool> {
        self.0.unlock(layout, elem, reason, who)
    }
    fn create_instance_overlay<'a>(
        &'a self,
        layout: &'a LayoutId,
        lang: Option<&'a str>,
        title: Option<&'a str>,
        who: &'a Who,
    ) -> Pending<'a, OverlayId> {
        self.0.create_instance_overlay(layout, lang, title, who)
    }
}
