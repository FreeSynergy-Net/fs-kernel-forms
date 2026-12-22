//! `[[op]]` of a fill: the overlay ops with the words of the wire (`op = set|remove|insert|move`, `kind` and `elem` of the
//! target, `field`, `value`, `anchor`, `position`, `new`; an `insert` also has `[op.with]`, the fields of the new menu entry or action). No `expect`: it is taken from the template.
//!
//! Pattern: Adapter (tree to model) with a collecting error list.

use fs_forms_layout::{ElemId, ElemKind, ElemRef, Item, NewBody, OpKind, OpName, Value, Words};

use crate::fields::{Ctx, Fields};
use crate::tree::Tree;
use crate::{read, read_action};

pub(crate) fn ops(f: &mut Fields<'_>, cx: &mut Ctx<'_>) -> Vec<Item<OpKind>> {
    let mut out = Vec::new();
    for t in f.list(cx, "op") {
        let Some(mut o) = Fields::new(t, "op", cx) else {
            continue;
        };
        let line = o.line();
        // a value of any type: read it before the keys are checked
        let value = value(t, &mut o, cx);
        let v = one(&mut o, cx, value);
        o.done(cx);
        if let Some(v) = v {
            out.push(Item {
                elem: None,
                line,
                v,
            });
        }
    }
    out
}

/// The key `value`: text, whole number or yes/no; absent = unset.
fn value(table: &Tree, o: &mut Fields<'_>, cx: &mut Ctx<'_>) -> Value {
    let Tree::Obj(pairs, _) = table else {
        return Value::None;
    };
    match pairs.iter().find(|(k, _)| k == "value").map(|(_, v)| v) {
        None => Value::None,
        Some(Tree::Int(_)) => o.int(cx, "value").map_or(Value::None, Value::Int),
        Some(Tree::Bool(_)) => o.bool(cx, "value").map_or(Value::None, Value::Bool),
        Some(_) => o.str(cx, "value").map_or(Value::None, Value::Text),
    }
}

fn id(o: &mut Fields<'_>, cx: &mut Ctx<'_>, key: &str) -> Option<ElemId> {
    let line = o.line();
    let text = o.req_str(cx, key);
    ElemId::parse(&text)
        .map_err(|c| cx.errs.push(c.with_text("line", line.to_string())))
        .ok()
}

fn word<T>(
    o: &mut Fields<'_>,
    cx: &mut Ctx<'_>,
    key: &str,
    read: impl Fn(&str) -> Option<T>,
) -> Option<T> {
    let line = o.line();
    let text = o.req_str(cx, key);
    let got = read(&text);
    if got.is_none() {
        cx.bad_at(line, "type", &text);
    }
    got
}

fn target(o: &mut Fields<'_>, cx: &mut Ctx<'_>) -> Option<ElemRef> {
    let kind = word(o, cx, "kind", ElemKind::parse);
    let elem = id(o, cx, "elem");
    Some(ElemRef {
        kind: kind?,
        elem: elem?,
    })
}

/// The `with` table of an `insert`: the fields of the new element, read like an element of that kind in a template (without
/// `elem`: the id is `new`). The two kinds a fill can insert are told apart here only.
fn body(o: &mut Fields<'_>, cx: &mut Ctx<'_>, kind: Option<ElemKind>) -> Option<NewBody> {
    if !o.has_list("with") {
        cx.bad_at(o.line(), "key-missing", "with");
    }
    let t = o.raw_table(cx, "with")?;
    let mut f = Fields::new(t, "with", cx)?;
    let got = match kind? {
        ElemKind::Menu => Some(NewBody::Menu(read::menu_entry(&mut f, cx))),
        ElemKind::Action => Some(NewBody::Action(read_action::action(&mut f, cx))),
        _ => {
            cx.bad_at(f.line(), "type", "with"); // only a menu entry or an action can be inserted
            None
        }
    };
    f.done(cx);
    got
}

fn one(o: &mut Fields<'_>, cx: &mut Ctx<'_>, value: Value) -> Option<OpKind> {
    let line = o.line();
    // the closed set of ops, told apart here only
    let op = o.req_str(cx, "op");
    match OpName::from_word(&op) {
        Some(OpName::Set) => {
            let target = target(o, cx);
            let field = word(o, cx, "field", Words::from_word);
            Some(OpKind::Set {
                target: target?,
                field: field?,
                value,
                expect: Value::None,
            })
        }
        Some(OpName::Remove) => Some(OpKind::Remove {
            target: target(o, cx)?,
        }),
        Some(OpName::Insert) => {
            let kind = word(o, cx, "kind", ElemKind::parse);
            let new_elem = id(o, cx, "new");
            let anchor = id(o, cx, "anchor");
            let position = word(o, cx, "position", Words::from_word);
            let body = body(o, cx, kind);
            Some(OpKind::Insert {
                kind: kind?,
                new_elem: new_elem?,
                anchor: anchor?,
                position: position?,
                body,
            })
        }
        Some(OpName::Move) => {
            let target = target(o, cx);
            let anchor = id(o, cx, "anchor");
            let position = word(o, cx, "position", Words::from_word);
            Some(OpKind::Move {
                target: target?,
                anchor: anchor?,
                position: position?,
            })
        }
        None => {
            cx.bad_at(line, "type", &op);
            None
        }
    }
}
