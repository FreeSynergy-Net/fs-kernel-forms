//! The tree to the raw description (layer 1), format 3 (older formats are refused with `format-old`). The `elem` of a node is needed (the check reports
//! `elem-missing`); attributes get theirs from their path. Keys, types, words: every problem is collected, with its line where the file can tell.
//!
//! Pattern: Adapter (tree to model) with a collecting error list.

use fs_forms_layout::{
    BindFrom, BindingDoc, FrontendKey, Item, LayoutDoc, MenuDoc, MenuKind, MessageDoc, OrderDoc,
    PageDoc, RequiresDoc, SourceDoc, SourceScope, ViewDoc,
};

use crate::fields::{Ctx, Fields};
use crate::keys::{
    bind as kb, doc, menu as km, message as kmsg, page as kp, requires as kr, source as ks,
    view as kv,
};
use crate::read_action::{action, reference};
use crate::read_place::places;
use crate::tree::Tree;
use fs_forms_layout::Words;

pub(crate) fn word<W: Words>(f: &mut Fields<'_>, cx: &mut Ctx<'_>, key: &str) -> Option<W> {
    let w = f.str(cx, key)?;
    let got = W::from_word(&w);
    if got.is_none() {
        cx.bad("type", &w);
    }
    got
}

/// The `scope` of a source: a host word or a valid scope token; a broken grammar is `import-invalid` `scope-invalid`.
fn scope(f: &mut Fields<'_>, cx: &mut Ctx<'_>) -> Option<SourceScope> {
    let w = f.str(cx, ks::SCOPE)?;
    let got = SourceScope::from_text(&w);
    if got.is_none() {
        cx.bad("scope-invalid", &w);
    }
    got
}

/// Reads every element of a list with `one`, which gets the table fields and returns the value.
pub(crate) fn items<'a, T>(
    list: &'a [Tree],
    what: &'a str,
    cx: &mut Ctx<'_>,
    mut one: impl FnMut(&mut Fields<'a>, &mut Ctx<'_>) -> T,
) -> Vec<Item<T>> {
    let mut out = Vec::new();
    for t in list {
        let Some(mut f) = Fields::new(t, what, cx) else {
            continue;
        };
        let (elem, line) = f.elem(cx);
        let v = one(&mut f, cx);
        f.done(cx);
        out.push(Item { elem, line, v });
    }
    out
}

/// The engine of every frontend file read here: the one engine that ever ran them (an absent `engine` means it; another one is refused).
const ONE_ENGINE: &str = "fs-forms-run";

/// The whole document of a frontend file: the header was read and checked by `fs-format-fsf` (`header`); here the header keys are only consumed and
/// the body is read. A frontend file has no format number: the body is format 4.
pub(crate) fn layout_doc(
    root: &Tree,
    header: &fs_format_fsf::FrontendHeader,
    cx: &mut Ctx<'_>,
) -> Option<LayoutDoc> {
    let mut f = Fields::new(root, doc::FORMAT, cx)?;
    for key in [
        doc::FORMAT,
        doc::NAME,
        doc::ENGINE,
        doc::TITLE,
        doc::EXTENDS,
        doc::STYLE,
    ] {
        let _ = f.str(cx, key); // consumed: the value is the header's, checked by the one reader
    }
    if header.engine().is_some_and(|engine| engine != ONE_ENGINE) {
        cx.bad("engine-unsupported", doc::ENGINE);
        f.done(cx);
        return None; // the legacy reader runs the one engine it ever had
    }
    let Some(extends) = header.extends() else {
        cx.bad("key-missing", doc::EXTENDS);
        f.done(cx);
        return None;
    };
    let key = FrontendKey {
        extends: extends.to_owned(),
        frontend: header.name().as_str().to_owned(),
    };
    let head = Head {
        exec: ONE_ENGINE.to_owned(),
        title_key: header.title().to_owned(),
        style: header.style().map(str::to_owned),
    };
    let mut doc = body_after_head(&mut f, cx, fs_forms_layout::FORMAT_KNOWN, key, head);
    // `[sample]` is handed on as text; its keys are checked by its one reader (`fs-forms-testdata`), not here
    doc.sample = sample(&mut f, cx);
    doc.form_by_kind = crate::read_kinds::form_by_kind(&mut f, cx);
    f.done(cx);
    Some(doc)
}

/// The section `[sample]` as TOML text.
pub(crate) fn sample(f: &mut Fields<'_>, cx: &mut Ctx<'_>) -> Option<String> {
    f.raw_table(cx, doc::SAMPLE)
        .map(|t| crate::emit::to_toml(&Tree::obj(vec![(doc::SAMPLE, t.clone())])))
}

/// The `[[message]]` list.
pub(crate) fn messages(f: &mut Fields<'_>, cx: &mut Ctx<'_>) -> Vec<Item<MessageDoc>> {
    items(f.list(cx, doc::MESSAGE), doc::MESSAGE, cx, |f, cx| {
        MessageDoc {
            key: f.req_str(cx, kmsg::KEY),
            lang: f.req_str(cx, kmsg::LANG),
            message: f.req_str(cx, kmsg::TEXT),
        }
    })
}

/// The head values of a description: the engine, the title key and the style.
pub(crate) struct Head {
    pub(crate) exec: String,
    pub(crate) title_key: String,
    pub(crate) style: Option<String>,
}

/// Everything a template shares with a frontend, from `exec` to the messages: the head keys are read here.
pub(crate) fn body(
    f: &mut Fields<'_>,
    cx: &mut Ctx<'_>,
    format: u32,
    key: FrontendKey,
) -> LayoutDoc {
    let head = Head {
        exec: f.req_str(cx, doc::EXEC),
        title_key: f.req_str(cx, doc::TITLE),
        style: f.str(cx, doc::STYLE),
    };
    body_after_head(f, cx, format, key, head)
}

/// The body of a description, from `[[requires]]` to the messages, after its head was read.
pub(crate) fn body_after_head(
    f: &mut Fields<'_>,
    cx: &mut Ctx<'_>,
    format: u32,
    key: FrontendKey,
    head: Head,
) -> LayoutDoc {
    let Head {
        exec,
        title_key,
        style,
    } = head;
    let requires = items(f.list(cx, doc::REQUIRES), doc::REQUIRES, cx, |f, cx| {
        RequiresDoc {
            range: f.req_str(cx, kr::CONTRACT),
        }
    });
    let sources = items(f.list(cx, doc::SOURCE), doc::SOURCE, cx, |f, cx| {
        let _ = f.uint(cx, ks::N); // the number is the position; kept for readers of the file
        SourceDoc {
            range: f.req_str(cx, ks::CONTRACT),
            data_type: f.req_str(cx, ks::TYPE),
            scope: scope(f, cx),
        }
    });
    let menu = menus(f.list(cx, doc::MENU), cx);
    let pages = items(f.list(cx, doc::PAGE), doc::PAGE, cx, |f, cx| PageDoc {
        page: f.req_str(cx, kp::PAGE),
        frame: f.req_str(cx, kp::FRAME),
        navigation: word(f, cx, kp::NAVIGATION).unwrap_or(fs_forms_layout::Navigation::Single),
        blocks: Vec::new(),
        places: places(f.list(cx, kp::PLACE), cx),
    });
    let actions = items(f.list(cx, doc::ACTION), doc::ACTION, cx, action);
    let views = items(f.list(cx, doc::VIEW), doc::VIEW, cx, view);
    LayoutDoc {
        format,
        key,
        exec,
        title_key,
        style,
        requires,
        sources,
        menu,
        pages,
        actions,
        views,
        messages: messages(f, cx),
        sample: None,
        form_by_kind: Vec::new(),
    }
}

fn menus(list: &[Tree], cx: &mut Ctx<'_>) -> Vec<Item<MenuDoc>> {
    items(list, doc::MENU, cx, menu_entry)
}

/// The keys of one menu line (also the `with` table of an `insert` op); its children are read in the same call.
pub(crate) fn menu_entry(f: &mut Fields<'_>, cx: &mut Ctx<'_>) -> MenuDoc {
    let kind = word::<MenuKind>(f, cx, km::KIND).unwrap_or(MenuKind::Menu);
    let source = f.uint(cx, km::SOURCE);
    let command = f.str(cx, km::COMMAND);
    MenuDoc {
        kind,
        label_key: f.str(cx, km::LABEL),
        command: source.zip(command),
        on: word(f, cx, km::ON),
        shortcut: f.str(cx, km::KEY),
        view: f.str(cx, km::VIEW),
        children: items(f.list(cx, km::ENTRIES), km::ENTRIES, cx, menu_entry),
    }
}

pub(crate) fn binding(f: &mut Fields<'_>, cx: &mut Ctx<'_>) -> BindingDoc {
    let (slot, nth) = (f.req_str(cx, kb::SLOT), f.uint(cx, kb::NTH).unwrap_or(0));
    let (field, role) = (f.str(cx, kb::FIELD), f.str(cx, kb::ROLE));
    let (grouping, order, command) = (
        f.str(cx, kb::GROUPING),
        f.str(cx, kb::ORDER),
        f.str(cx, kb::COMMAND),
    );
    let (lock, condition) = (
        f.bool(cx, kb::LOCK).unwrap_or(false),
        f.bool(cx, kb::CONDITION).unwrap_or(false),
    );
    let from = match (field, grouping, order, command) {
        (Some(path), _, _, _) => BindFrom::Field {
            path,
            role: role.unwrap_or_default(),
        },
        (_, Some(g), _, _) => BindFrom::Grouping(g),
        (_, _, Some(o), _) => BindFrom::Order(o),
        (_, _, _, Some(c)) => BindFrom::Command(c),
        _ if lock => BindFrom::Lock,
        _ if condition => BindFrom::Condition,
        _ => BindFrom::Records,
    };
    let source = f.uint(cx, kb::SOURCE);
    let schemes = f.has_list(kb::SCHEMES).then(|| scheme_items(f, cx));
    BindingDoc {
        slot,
        nth,
        from,
        schemes,
        source,
    }
}

/// Scheme entries are tables `{ elem, scheme }` (format 2) or plain names (format 1).
fn scheme_items(f: &mut Fields<'_>, cx: &mut Ctx<'_>) -> Vec<Item<String>> {
    let mut out = Vec::new();
    for t in f.list(cx, kb::SCHEMES) {
        match t {
            Tree::Str(s) => out.push(Item {
                elem: None,
                line: cx.line_of(&format!("\"{s}\"")),
                v: s.clone(),
            }),
            Tree::Obj(..) => {
                let one = std::slice::from_ref(t);
                out.extend(items(one, kb::SCHEMES, cx, |f, cx| {
                    f.req_str(cx, kb::SCHEME)
                }));
            }
            _ => cx.bad("type", kb::SCHEMES),
        }
    }
    out
}

fn view(f: &mut Fields<'_>, cx: &mut Ctx<'_>) -> ViewDoc {
    ViewDoc {
        view: f.req_str(cx, kv::VIEW),
        block: f.str(cx, kv::BLOCK),
        owner: f.str(cx, kv::OWNER).and_then(|o| reference(cx, &o)),
        grouping: f.str(cx, kv::GROUPING),
        search_kind: f.str(cx, kv::SEARCH),
        filter: None, // filters are not part of this cut: a `filter` key is reported as key-unknown
        orders: items(f.list(cx, kv::ORDER), kv::ORDER, cx, |f, cx| OrderDoc {
            by: word(f, cx, kv::order::BY).unwrap_or(fs_forms_layout::OrderBy::Field),
            name: f.req_str(cx, kv::order::NAME),
            descending: f.bool(cx, kv::order::DESCENDING).unwrap_or(false),
        }),
    }
}
