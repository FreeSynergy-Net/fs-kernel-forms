//! The tree of places of a page (format 3): `[[page.place]]` holds exactly one of `block` or `frame`; a frame has children
//! `[[page.place.place]]`; attributes are ONE table `set = { name = "value" }`. The name of the place is the key `at`
//! (the key `place` is the list of children: a table cannot hold a string and a list under one key).
//!
//! Pattern: Composite reader (recursion like the menu entries) with a collecting error list.

use fs_forms_layout::{
    AttrDoc, AttrValue, BlockDoc, ElemId, EmbedDoc, FrameDoc, FrontendKey, Item, PlaceNode,
    Placement, Shown, Words,
};

use crate::fields::{Ctx, Fields};
use crate::keys::place as k;
use crate::read::{binding, items};
use crate::tree::Tree;

/// The attributes of a node: the table `set`, every value a string or the table `{ setting = "key" }`; names are unique by the table itself, in byte order of the name.
fn attrs(f: &mut Fields<'_>, cx: &mut Ctx<'_>) -> Vec<Item<AttrDoc>> {
    let line = f.line();
    let Some((pairs, _)) = f.table(cx, k::SET) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for (name, v) in pairs {
        if let Some(value) = attr_value(v) {
            out.push(Item {
                elem: None,
                line,
                v: AttrDoc {
                    name: name.clone(),
                    value,
                },
            });
        } else {
            // a table that is not `{ setting = "..." }`, or any other type
            let cause = if matches!(v, Tree::Obj(..)) {
                "attr-setting-shape"
            } else {
                "type"
            };
            cx.bad_at(line, cause, name);
        }
    }
    out.sort_by(|a, b| a.v.name.cmp(&b.v.name)); // the order of attributes has no meaning: byte order of the name (JSON keys are sorted too)
    out
}

/// The value of an attribute: a string is a text, the table with the one key `setting` (a string) is a setting reference.
fn attr_value(v: &Tree) -> Option<AttrValue> {
    match v {
        Tree::Str(text) => Some(AttrValue::Text(text.clone())),
        Tree::Obj(pairs, _) => match pairs.as_slice() {
            [(key, Tree::Str(setting))] if key == k::SETTING => {
                Some(AttrValue::Setting(setting.clone()))
            }
            _ => None,
        },
        _ => None,
    }
}

fn node(f: &mut Fields<'_>, cx: &mut Ctx<'_>) -> PlaceNode {
    let place = f.req_str(cx, k::AT);
    if f.has_list(k::FRONTEND) {
        return PlaceNode::Frontend(embed(f, cx, place));
    }
    let (block, frame) = (f.str(cx, k::BLOCK), f.str(cx, k::FRAME));
    let set = attrs(f, cx);
    match (block, frame) {
        (None, Some(frame)) => PlaceNode::Frame(FrameDoc {
            name: f.str(cx, k::NAME),
            title_key: f.str(cx, k::TITLE),
            place,
            frame,
            set,
            children: places(f.list(cx, k::PLACE), cx),
        }),
        (block, other) => {
            if block.is_none() {
                cx.bad_at(f.line(), "key-missing", ""); // neither block nor frame
            } else if other.is_some() {
                cx.bad_at(f.line(), "place-block-and-frame", k::FRAME);
            }
            PlaceNode::Block(BlockDoc {
                name: f.str(cx, k::NAME),
                place,
                block: block.unwrap_or_default(),
                source: f.uint(cx, k::SOURCE),
                title_key: f.str(cx, k::TITLE),
                text_key: f.str(cx, k::TEXT),
                set,
                bindings: items(f.list(cx, k::BIND), k::BIND, cx, binding),
            })
        }
    }
}

/// The places of a page or of a frame, in file order. A frontend node needs its `elem` (the window id is built from it).
pub(crate) fn places(list: &[Tree], cx: &mut Ctx<'_>) -> Vec<Item<PlaceNode>> {
    let out = items(list, k::PLACE, cx, node);
    for i in out
        .iter()
        .filter(|i| i.elem.is_none() && matches!(i.v, PlaceNode::Frontend(_)))
    {
        cx.bad_at(i.line, "key-missing", crate::keys::ELEM);
    }
    out
}

/// A frontend node: `frontend = { extends = "...", frontend = "..." }`, `mode` (panel, window), `shown` (start, on-open),
/// `scope-from` (id of a neighbour), `user` (list of flags). `block`, `frame` and `set` do not belong here: `block` and `frame`
/// are reported at once, `set` as an unknown key by `done`.
fn embed(f: &mut Fields<'_>, cx: &mut Ctx<'_>, place: String) -> EmbedDoc {
    let line = f.line();
    let key = match f.table(cx, k::FRONTEND) {
        Some((pairs, tline)) => {
            let find = |k: &str| {
                pairs.iter().find_map(|(n, v)| match v {
                    Tree::Str(s) if n == k => Some(s.clone()),
                    _ => None,
                })
            };
            for (n, _) in pairs
                .iter()
                .filter(|(n, _)| n != k::KEY_EXTENDS && n != k::KEY_FRONTEND)
            {
                cx.bad_at(tline, "key-unknown", n);
            }
            let (extends, name) = (find(k::KEY_EXTENDS), find(k::KEY_FRONTEND));
            if extends.is_none() || name.is_none() {
                cx.bad_at(tline, "key-missing", k::FRONTEND);
            }
            FrontendKey {
                extends: extends.unwrap_or_default(),
                frontend: name.unwrap_or_default(),
            }
        }
        None => FrontendKey {
            extends: String::new(),
            frontend: String::new(),
        },
    };
    EmbedDoc {
        place,
        key,
        mode: word_or::<Placement>(f, cx, k::MODE, "mode-unknown").unwrap_or_default(),
        shown: word_or::<Shown>(f, cx, k::SHOWN, "shown-unknown").unwrap_or_default(),
        scope_from: f
            .str(cx, k::SCOPE_FROM)
            .and_then(|s| match ElemId::parse(&s) {
                Ok(e) => Some(e),
                Err(c) => {
                    cx.errs.push(c.with_text("line", line.to_string()));
                    None
                }
            }),
        user: user_flags(f, cx),
    }
}

/// A closed word of the table; an unknown one is `import-invalid` with the `cause` (never a silent default).
fn word_or<W: Words>(f: &mut Fields<'_>, cx: &mut Ctx<'_>, key: &str, cause: &str) -> Option<W> {
    let line = f.line();
    let w = f.str(cx, key)?;
    let got = W::from_word(&w);
    if got.is_none() {
        cx.bad_at(line, cause, &w);
    }
    got
}

fn user_flags(f: &mut Fields<'_>, cx: &mut Ctx<'_>) -> Vec<String> {
    let line = f.line();
    f.list(cx, k::USER)
        .iter()
        .filter_map(|t| {
            if let Tree::Str(s) = t {
                Some(s.clone())
            } else {
                cx.bad_at(line, "type", k::USER);
                None
            }
        })
        .collect()
}
