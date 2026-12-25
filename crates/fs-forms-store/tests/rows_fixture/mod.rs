//! The shared fixture of the row tests: one layout that touches every table, and its metadata.
#![allow(clippy::too_many_lines)]

use fs_forms_layout::*;
use fs_forms_store::*;
use fs_kernel_types::{BasicValue, ObjectId, Reference, Utc};

pub fn elem(s: &str) -> ElemId {
    ElemId::parse(s).unwrap()
}
pub fn it<T>(e: &str, v: T) -> Item<T> {
    Item {
        elem: Some(elem(e)),
        line: 0,
        v,
    }
}
pub fn menu(kind: MenuKind, kids: Vec<Item<MenuDoc>>) -> MenuDoc {
    MenuDoc {
        kind,
        label_key: Some("m".into()),
        command: None,
        on: Some(OnWhat::Always),
        shortcut: None,
        view: None,
        children: kids,
    }
}

pub fn layout() -> Layout {
    let cmd = MenuDoc {
        kind: MenuKind::Command,
        label_key: None,
        command: Some((1, "create".into())),
        on: None,
        shortcut: Some("ctrl+n".into()),
        view: None,
        children: vec![],
    };
    let bind = |slot: &str, nth, from, schemes| BindingDoc {
        slot: slot.into(),
        nth,
        from,
        schemes,
        source: None,
    };
    let field = BindFrom::Field {
        path: "homepage".into(),
        role: "input".into(),
    };
    let block = BlockDoc {
        name: None,
        place: "main".into(),
        block: "board".into(),
        source: Some(1),
        title_key: Some("t".into()),
        text_key: Some("tx".into()),
        set: Vec::new(),
        bindings: vec![
            it(
                "binding:a",
                bind(
                    "value",
                    0,
                    field,
                    Some(vec![
                        it("scheme:a/0", "ssh".to_owned()),
                        it("scheme:a/1", "https".to_owned()),
                    ]),
                ),
            ),
            it(
                "binding:b",
                bind("group", 0, BindFrom::Grouping("status".into()), None),
            ),
            it("binding:c", bind("rows", 0, BindFrom::Records, None)),
        ],
    };
    let doc = LayoutDoc {
        format: 2,
        key: FrontendKey {
            extends: "net.example.Tasks".into(),
            frontend: "board".into(),
        },
        exec: "fs-forms-run".into(),
        title_key: "board-title".into(),
        style: Some("default".into()),
        requires: vec![it(
            "requires:t",
            RequiresDoc {
                range: "tasks@>=0.2.0, <0.3.0".into(),
            },
        )],
        sources: vec![it(
            "source:1",
            SourceDoc {
                range: "tasks@>=0.0.1, <0.1.0".into(),
                data_type: "Task".into(),
                scope: Some(SourceScope::SelectedList),
            },
        )],
        menu: vec![
            it("menu:0", menu(MenuKind::Menu, vec![it("menu:0.0", cmd)])),
            it(
                "menu:1",
                menu(MenuKind::Standard(MenuStandard::Help), vec![]),
            ),
            it(
                "menu:2",
                MenuDoc {
                    view: Some("mine".into()),
                    ..menu(MenuKind::View, vec![])
                },
            ),
            it(
                "menu:3",
                MenuDoc {
                    label_key: None,
                    ..menu(MenuKind::Separator, vec![])
                },
            ),
        ],
        pages: vec![it(
            "page:board",
            PageDoc {
                page: "board".into(),
                frame: "workbench".into(),
                navigation: Navigation::ListDetail,
                blocks: vec![it("block:main", block)],
                places: vec![],
            },
        )],
        actions: vec![it(
            "action:1",
            ActionDoc {
                trigger: Trigger::Drop,
                at: Some(fs_forms_layout::ElemId::parse("block:main").expect("id")),
                target: ActionTarget::Command {
                    source: 1,
                    command: "create".into(),
                },
                confirm: Some(Confirm::None),
            },
        )],
        views: vec![it(
            "view:mine",
            ViewDoc {
                view: "mine".into(),
                block: None,
                owner: Some(Reference::parse("https://example.org/p").unwrap()),
                grouping: Some("status".into()),
                orders: vec![it(
                    "order:1",
                    OrderDoc {
                        by: OrderBy::Field,
                        name: "due".into(),
                        descending: true,
                    },
                )],
                filter: None,
                search_kind: Some("live".into()),
            },
        )],
        messages: vec![
            it(
                "message:board-title/de",
                MessageDoc {
                    key: "board-title".into(),
                    lang: "de".into(),
                    message: "Aufgaben".into(),
                },
            ),
            it(
                "message:board-title/en",
                MessageDoc {
                    key: "board-title".into(),
                    lang: "en".into(),
                    message: "Tasks".into(),
                },
            ),
        ],
        sample: None,
        form_by_kind: vec![],
    };
    doc.check(&OpenCatalog, &Limits::declared()).unwrap()
}

pub fn meta() -> LayoutMeta {
    LayoutMeta {
        id: LayoutId(ObjectId([1; 16])),
        origin: Origin::Package,
        package: Some(PackageRef {
            package: "net.example.pkg".into(),
            version: "1.0".into(),
        }),
        owner: None,
        rev: Rev(1),
        created: Utc::from_millis(10),
        updated: Utc::from_millis(10),
        updated_by: Reference::parse("https://example.org/p").unwrap(),
    }
}
