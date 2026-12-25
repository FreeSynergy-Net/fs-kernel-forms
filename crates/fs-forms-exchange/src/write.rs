//! The model to the canonical tree (always format 4). Order: lists in the order of the model (= their `seq`), bindings by
//! (slot in byte order, nth), scheme lists NEVER sorted (suggestion order), messages by (key, lang) in byte order.
//! Views of a person (with `owner`) are left out unless asked for: they are the person's data, not the package's.
//!
//! Pattern: Adapter (model to tree).

use fs_forms_layout::{
    ActionTarget, BindFrom, BindingDoc, Item, Layout, LayoutCode, MenuDoc, PageDoc,
};
use fs_kernel_types::coded::Coded;
use fs_kernel_types::{BasicValue, CheckedName};

use crate::keys::{
    self, action as ka, bind as kb, doc, menu as km, message as kmsg, page as kp, requires as kr,
    source as ks, view as kv,
};
use crate::tree::Tree;
use crate::write_place::places;
use fs_forms_layout::Words;

pub(crate) type Pairs = Vec<(&'static str, Tree)>;

pub(crate) fn elem<T>(i: &Item<T>) -> (&'static str, Tree) {
    (
        keys::ELEM,
        Tree::s(i.elem.as_ref().map_or("", |e| e.as_str())),
    )
}
pub(crate) fn int(v: u32) -> Tree {
    Tree::Int(i64::from(v))
}
pub(crate) fn opt(p: &mut Pairs, k: &'static str, v: Option<&String>) {
    if let Some(v) = v {
        p.push((k, Tree::s(v)));
    }
}
pub(crate) fn list<T>(items: &[Item<T>], f: impl Fn(&Item<T>) -> Tree) -> Tree {
    Tree::Arr(items.iter().map(f).collect())
}
pub(crate) fn obj(p: Pairs) -> Tree {
    Tree::obj(p)
}

#[allow(clippy::many_single_char_names)] // l, d, p, q, v, i: the layout, its doc, the pairs of the table being built
/// The tree of a layout. `own_views`: include views that have an owner.
pub(crate) fn layout_tree(l: &Layout, own_views: bool) -> Result<Tree, Coded<LayoutCode>> {
    let d = l.doc();
    let mut p: Pairs = vec![
        (
            doc::SCHEMA,
            Tree::Int(i64::from(fs_forms_layout::FORMAT_KNOWN)),
        ),
        (doc::KIND, Tree::s("frontend")),
        (doc::ID, Tree::s(&d.key.frontend)),
        (doc::EXTENDS, Tree::s(&d.key.extends)),
        (doc::EXEC, Tree::s(&d.exec)),
        (doc::TITLE, Tree::s(&d.title_key)),
    ];
    opt(&mut p, doc::STYLE, d.style.as_ref());
    p.push((
        doc::REQUIRES,
        list(&d.requires, |i| {
            obj(vec![elem(i), (kr::CONTRACT, Tree::s(&i.v.range))])
        }),
    ));
    let sources = d.sources.iter().enumerate().map(|(n, i)| {
        let mut q = vec![
            elem(i),
            (ks::N, int(u32::try_from(n + 1).unwrap_or(u32::MAX))),
            (ks::CONTRACT, Tree::s(&i.v.range)),
            (ks::TYPE, Tree::s(&i.v.data_type)),
        ];
        if let Some(s) = &i.v.scope {
            q.push((ks::SCOPE, Tree::s(s.text())));
        }
        obj(q)
    });
    p.push((doc::SOURCE, Tree::Arr(sources.collect())));
    p.push((doc::MENU, list(&d.menu, menu)));
    let pages = d.pages.iter().map(page).collect::<Result<Vec<_>, _>>()?;
    p.push((doc::PAGE, Tree::Arr(pages)));
    p.push((
        doc::ACTION,
        list(&d.actions, |i| {
            let mut q = vec![elem(i), (ka::TRIGGER, Tree::s(i.v.trigger.word()))];
            if let Some(at) = &i.v.at {
                q.push((ka::AT, Tree::s(at.as_str())));
            }
            match &i.v.target {
                ActionTarget::Command { source, command } => {
                    q.push((ka::SOURCE, int(*source)));
                    q.push((ka::COMMAND, Tree::s(command)));
                }
                ActionTarget::Workflow(w) => q.push((ka::WORKFLOW, Tree::s(w.as_str()))),
                ActionTarget::Open { elem } => q.push((ka::OPEN, Tree::s(elem.as_str()))),
            }
            if let Some(c) = i.v.confirm {
                q.push((ka::CONFIRM, Tree::s(c.word())));
            }
            obj(q)
        }),
    ));
    let views = views_tree(d, own_views)?;
    p.push((doc::VIEW, Tree::Arr(views)));
    // messages are in (key, lang) order by the invariant of `Layout`
    let msgs = d.messages.iter().map(|i| {
        obj(vec![
            elem(i),
            (kmsg::KEY, Tree::s(&i.v.key)),
            (kmsg::LANG, Tree::s(&i.v.lang)),
            (kmsg::TEXT, Tree::s(&i.v.message)),
        ])
    });
    p.push((doc::MESSAGE, Tree::Arr(msgs.collect())));
    if let Some(text) = &d.sample {
        p.push((doc::SAMPLE, sample_table(text)?));
    }
    if !d.form_by_kind.is_empty() {
        p.push((doc::FORM_BY_KIND, form_by_kind_table(&d.form_by_kind)));
    }
    Ok(obj(p))
}

/// The `[[view]]` tables; a view with a filter cannot be written yet (`export-failed`).
fn views_tree(
    d: &fs_forms_layout::LayoutDoc,
    own_views: bool,
) -> Result<Vec<Tree>, Coded<LayoutCode>> {
    let mut views = Vec::new();
    for v in d.views.iter().filter(|v| own_views || v.v.owner.is_none()) {
        if v.v.filter.is_some() {
            return Err(Coded::new(LayoutCode::ExportFailed)
                .with_text("file", "")
                .with_text("kind", "filter-not-supported-yet"));
        }
        let mut q = vec![elem(v), (kv::VIEW, Tree::s(&v.v.view))];
        opt(
            &mut q,
            kv::OWNER,
            v.v.owner.as_ref().map(BasicValue::canonical).as_ref(),
        );
        opt(&mut q, kv::BLOCK, v.v.block.as_ref());
        opt(&mut q, kv::GROUPING, v.v.grouping.as_ref());
        opt(&mut q, kv::SEARCH, v.v.search_kind.as_ref());
        q.push((
            kv::ORDER,
            list(&v.v.orders, |o| {
                obj(vec![
                    elem(o),
                    (kv::order::BY, Tree::s(o.v.by.word())),
                    (kv::order::NAME, Tree::s(&o.v.name)),
                    (kv::order::DESCENDING, Tree::Bool(o.v.descending)),
                ])
            }),
        ));
        views.push(obj(q));
    }
    Ok(views)
}

/// The section `[form-by-kind."<command>"]`: one table per command (in order of first appearance), its rows kind word = form text.
fn form_by_kind_table(rows: &[fs_forms_layout::KindForm]) -> Tree {
    let mut commands: Vec<(String, Vec<(String, Tree)>)> = Vec::new();
    for row in rows {
        let entry = (row.mark.clone(), Tree::s(&row.form));
        match commands.iter_mut().find(|(c, _)| *c == row.command) {
            Some((_, list)) => list.push(entry),
            None => commands.push((row.command.clone(), vec![entry])),
        }
    }
    Tree::Obj(
        commands
            .into_iter()
            .map(|(c, list)| (c, Tree::Obj(list, 0)))
            .collect(),
        0,
    )
}

/// The section `[sample]` as it was read: the text back to a tree, the table under its key.
fn sample_table(text: &str) -> Result<Tree, Coded<LayoutCode>> {
    match crate::tree::from_toml(text) {
        Ok(Tree::Obj(items, _)) => items
            .into_iter()
            .find(|(k, _)| k == doc::SAMPLE)
            .map(|(_, t)| t),
        _ => None,
    }
    .ok_or_else(|| {
        Coded::new(LayoutCode::ExportFailed)
            .with_text("file", "")
            .with_text("kind", "sample-not-toml")
    })
}

fn menu(i: &Item<MenuDoc>) -> Tree {
    let m = &i.v;
    let mut q = vec![elem(i), (km::KIND, Tree::s(m.kind.word()))];
    opt(&mut q, km::LABEL, m.label_key.as_ref());
    if let Some((s, c)) = &m.command {
        q.push((km::SOURCE, int(*s)));
        q.push((km::COMMAND, Tree::s(c)));
    }
    if let Some(o) = m.on {
        q.push((km::ON, Tree::s(o.word())));
    }
    opt(&mut q, km::KEY, m.shortcut.as_ref());
    opt(&mut q, km::VIEW, m.view.as_ref());
    q.push((km::ENTRIES, list(&m.children, menu)));
    obj(q)
}

fn page(i: &Item<PageDoc>) -> Result<Tree, Coded<LayoutCode>> {
    let p = &i.v;
    Ok(obj(vec![
        elem(i),
        (kp::PAGE, Tree::s(&p.page)),
        (kp::FRAME, Tree::s(&p.frame)),
        (kp::NAVIGATION, Tree::s(p.navigation.word())),
        (kp::PLACE, places(p)?),
    ]))
}

pub(crate) fn binding(i: &Item<BindingDoc>) -> Tree {
    let b = &i.v;
    let mut q = vec![elem(i), (kb::SLOT, Tree::s(&b.slot)), (kb::NTH, int(b.nth))];
    match &b.from {
        BindFrom::Records => {}
        BindFrom::Field { path, role } => {
            q.push((kb::FIELD, Tree::s(path)));
            q.push((kb::ROLE, Tree::s(role)));
        }
        BindFrom::Grouping(g) => q.push((kb::GROUPING, Tree::s(g))),
        BindFrom::Order(o) => q.push((kb::ORDER, Tree::s(o))),
        BindFrom::Command(c) => q.push((kb::COMMAND, Tree::s(c))),
        BindFrom::Lock => q.push((kb::LOCK, Tree::Bool(true))),
        BindFrom::Condition => q.push((kb::CONDITION, Tree::Bool(true))),
    }
    if let Some(n) = b.source {
        q.push((kb::SOURCE, int(n)));
    }
    if let Some(s) = &b.schemes {
        q.push((
            kb::SCHEMES,
            Tree::Arr(
                s.iter()
                    .map(|x| obj(vec![elem(x), (kb::SCHEME, Tree::s(&x.v))]))
                    .collect(),
            ),
        ));
    }
    obj(q)
}
