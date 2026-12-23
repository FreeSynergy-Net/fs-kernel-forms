//! The declaration of a placement arrives in the `DrawCtx` the component is given, and what a list reports as chosen there reaches
//! the scope of the page.
//!
//! Pattern: none (tests). Mutant (by hand, red): `with_page_scope` left out of `draw_ctx`.

use crate::SourceId;
use std::sync::Arc;

use fs_components_core::page_scope::PageScope;
use fs_components_core::row_commands::{ChoosingRows, RowEvents};
use fs_components_mf2::{NoDates, date_names};
use fs_components_styles::StyleId;
use fs_components_words::Locale;

use super::{Ctx, draw_ctx, has, mount};
use crate::after_write::AfterWrite;
use crate::place_info::{PlaceInfo, from_set};
use crate::records::NoRecords;

pub(crate) fn ctx() -> Ctx {
    Ctx {
        components: crate::components::Components::standard(),
        views: crate::window_views::WindowViews::default(),
        names: crate::part_names::PartNames::default(),
        referenced: std::sync::Arc::new(crate::referenced::NoReferencedActions),
        program_settings: None,
        relocalize: crate::window::localized::Relocalize::default(),
        style: Arc::new(|| StyleId::Craft),
        records: Arc::new(NoRecords),
        say: Arc::new(|key: &str| key.to_owned()),
        actions: Arc::default(),
        selections: Arc::default(),
        locale: Locale::english(),
        mounts: Arc::default(),
        after_write: AfterWrite::default(),
        feeds: Arc::default(),
        clock: Arc::new(fs_kernel_types::SystemClock),
        dates: date_names(&NoDates, &Locale::english()),
        overlays: Arc::new(fs_components_app::BlincOverlays::new(Arc::new(
            |k: &str| k.to_owned(),
        ))),
        scope: crate::page_scope::HostScope::new(),
        panels: std::sync::Arc::default(),
    }
}

fn place_of(info: &PlaceInfo) -> PlaceInfo {
    draw_ctx(
        &ctx(),
        "calendar",
        ("", SourceId::UNSAID),
        (StyleId::Craft, false),
        info,
    )
    .place
}

#[test]
fn week_compact_arrives_at_the_component() {
    let info = from_set([("view", "week"), ("variant", "compact")]);
    let got = place_of(&info);
    assert_eq!(got.view.as_deref(), Some("week"));
    assert_eq!(got.variant.as_deref(), Some("compact"));
}

#[test]
fn no_declaration_is_the_default() {
    assert_eq!(place_of(&from_set([])), PlaceInfo::default());
}

#[test]
fn two_placements_with_other_view_are_two_mounts() {
    let name = crate::blocks::forms_of_blocks()
        .into_iter()
        .map(|(n, _)| n)
        .find(|n| has(&crate::components::Components::standard(), n))
        .expect("a block with a view");
    let ctx = ctx();
    let (week, month) = (from_set([("view", "week")]), from_set([("view", "month")]));
    assert!(mount(&ctx, &name, ("", SourceId::UNSAID), &week).is_some());
    assert!(mount(&ctx, &name, ("", SourceId::UNSAID), &month).is_some());
    assert!(mount(&ctx, &name, ("", SourceId::UNSAID), &week).is_some());
    let slots = ctx.mounts.lock().unwrap();
    assert_eq!(slots.len(), 2, "one mount per (block, look, info)");
    assert_ne!(slots[0].info, slots[1].info);
}

#[test]
fn two_places_of_one_block_keep_each_its_mount_over_a_rebuild() {
    let name = crate::blocks::forms_of_blocks()
        .into_iter()
        .map(|(n, _)| n)
        .find(|n| has(&crate::components::Components::standard(), n))
        .expect("a block with a view");
    let ctx = ctx();
    let same = from_set([("view", "week")]);
    let first = mount(&ctx, &name, ("block:p/a", SourceId::UNSAID), &same).expect("a");
    assert!(mount(&ctx, &name, ("block:p/b", SourceId::UNSAID), &same).is_some());
    let again = mount(&ctx, &name, ("block:p/a", SourceId::UNSAID), &same).expect("a again");
    assert!(
        std::ptr::eq(
            Arc::as_ptr(&first).cast::<()>(),
            Arc::as_ptr(&again).cast::<()>()
        ),
        "place a was remounted: its state is gone"
    );
    assert_eq!(ctx.mounts.lock().unwrap().len(), 2, "one mount per place");
}

#[test]
fn the_clock_of_the_host_arrives_at_the_component() {
    let moment = fs_kernel_types::Utc::parse("2025-11-25T09:00:00Z").expect("rfc3339");
    let ctx = Ctx {
        clock: Arc::new(fs_kernel_types::FixedClock::at(moment)),
        ..ctx()
    };
    let got = draw_ctx(
        &ctx,
        "calendar",
        ("", SourceId::UNSAID),
        (StyleId::Craft, false),
        &PlaceInfo::default(),
    );
    // 2025-11-25 is day 20417 since 1970-01-01; the system clock would say another day
    assert_eq!(got.today_days(), 20_417);
}

#[test]
fn the_choice_of_a_list_is_the_choice_of_the_page() {
    let page = ctx();
    for block in ["grid", "table", "tree", "tile-grid"] {
        let given = draw_ctx(
            &page,
            block,
            ("", SourceId::UNSAID),
            (StyleId::Craft, false),
            &from_set([("scope", block)]),
        );
        ChoosingRows::in_window(&given).choose("urn:x");
        let chosen = page.scope.chosen(block);
        assert_eq!(chosen.as_deref(), Some("urn:x"), "{block}");
    }
}

/// The port of the window reaches the mounted detail page: a referring record there is asked about, on another block never.
#[test]
fn a_detail_page_asks_the_port_of_the_window_about_the_record_its_field_refers_to() {
    #[derive(Default)]
    struct Port(std::sync::Mutex<Vec<String>>);
    impl crate::referenced::ReferencedActions for Port {
        fn actions(
            &self,
            of: &fs_kernel_interfaces::module::TargetType,
            record: &fs_kernel_interfaces::module::RecordId,
        ) -> Vec<crate::referenced::ReferencedAction> {
            let asked = format!("{} {}", of.as_str(), record.as_str());
            self.0.lock().unwrap().push(asked);
            Vec::new()
        }
    }
    fs_components::blinc::theme::ThemeState::init_default();
    let port = Arc::new(Port::default());
    let ctx = Ctx {
        records: Arc::new(crate::referenced::offer_records()),
        referenced: port.clone(),
        ..ctx()
    };
    let info = PlaceInfo::default();
    let page = mount(&ctx, "detail-page", ("block:p/d", SourceId::UNSAID), &info).expect("a page");
    let _ = page.build(600.0, 400.0);
    assert_eq!(*port.0.lock().unwrap(), vec!["Package fs-maps".to_owned()]);
}
