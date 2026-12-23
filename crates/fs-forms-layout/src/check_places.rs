//! The checks of the tree of places (A5 F2): K4 a place the frame does not declare, K6 what a place takes and how many children,
//! K8 ids of one page, the depth limit, and K20 (`set` keys against the catalog, a warning that never blocks).
//!
//! Pattern: Template method: `check` calls these in a fixed order; each function only appends codes. The catalog is a Strategy
//! ([`CatalogRules`]); `OpenCatalog` is its Null Object and declares nothing, so nothing is checked against it.

use std::collections::HashMap;

use crate::check::CatalogRules;
use crate::codes::LayoutCode;
use crate::doc::{Item, LayoutDoc, PageDoc};
use crate::ids::{ElemId, ElemKind};
use crate::limits::Limits;
use crate::place::{AttrDoc, PlaceNode};
use fs_kernel_types::coded::Coded;

type Problems = Vec<Coded<LayoutCode>>;

fn elem<T>(i: &Item<T>) -> &str {
    i.elem.as_ref().map_or("", ElemId::as_str)
}

/// The catalog name of a node: its block or its frame.
fn name(n: &PlaceNode) -> &str {
    match n {
        PlaceNode::Block(b) => &b.block,
        PlaceNode::Frame(f) => &f.frame,
        PlaceNode::Frontend(_) => "frontend",
    }
}

/// Depth of the tree: a node on the page root is 1, a child of a frame there is 2 ...
fn depth(items: &[Item<PlaceNode>]) -> u32 {
    items
        .iter()
        .map(|i| match &i.v {
            PlaceNode::Frame(f) => 1 + depth(&f.children),
            PlaceNode::Block(_) | PlaceNode::Frontend(_) => 1,
        })
        .max()
        .unwrap_or(0)
}

/// Blocking checks of the tree of one page. A page without a tree (format 2, flat list) is not checked here.
pub(crate) fn check_tree(
    page: &Item<PageDoc>,
    catalog: &dyn CatalogRules,
    limits: &Limits,
    out: &mut Problems,
) {
    let p = &page.v;
    if p.places.is_empty() {
        return;
    }
    if depth(&p.places) > limits.place_depth_max {
        out.push(
            Coded::new(LayoutCode::TooMany)
                .with_text("what", "place-depth")
                .with_text("max", limits.place_depth_max.to_string())
                .with_text("by", limits.by.place_depth.as_str().to_string())
                .with_text("elem", elem(page).to_string()),
        );
    }
    level(&p.frame, elem(page), &p.places, catalog, out);
    page_ids(p, out);
    crate::check_attr_settings::check(p, out);
    crate::check_pane_limits::check(p, out);
}

/// K4 and K6 for the children of one frame (or of the page root, whose frame is `PageDoc.frame`), then for the frames below.
fn level(
    frame: &str,
    owner: &str,
    kids: &[Item<PlaceNode>],
    catalog: &dyn CatalogRules,
    out: &mut Problems,
) {
    if let Some(rules) = catalog.places_of(frame) {
        for k in kids {
            let place = k.v.place();
            let Some(rule) = rules.iter().find(|r| r.place == place) else {
                out.push(
                    Coded::new(LayoutCode::PlaceUnknown)
                        .with_text("elem", elem(k).to_string())
                        .with_text("frame", frame.to_string())
                        .with_text("place", place.to_string()),
                );
                continue;
            };
            let n = name(&k.v);
            if !rule.takes.is_empty() && !rule.takes.iter().any(|t| t == n) {
                out.push(
                    Coded::new(LayoutCode::PlaceTakes)
                        .with_text("elem", elem(k).to_string())
                        .with_text("place", place.to_string())
                        .with_text("name", n.to_string()),
                );
            }
        }
        for r in &rules {
            let count = kids.iter().filter(|k| k.v.place() == r.place).count();
            let count = u32::try_from(count).unwrap_or(u32::MAX);
            if count < r.min || count > r.max {
                out.push(
                    Coded::new(LayoutCode::PlaceCount)
                        .with_text("elem", owner.to_string())
                        .with_text("place", r.place.clone())
                        .with_text("count", count.to_string())
                        .with_text("min", r.min.to_string())
                        .with_text("max", r.max.to_string()),
                );
            }
        }
    }
    names(frame, kids, out);
    for k in kids {
        if let PlaceNode::Frame(f) = &k.v {
            level(&f.frame, elem(k), &f.children, catalog, out);
        }
    }
}

/// The `name` of a child place: only blocks and frames carry one.
fn child_name(n: &PlaceNode) -> Option<&Option<String>> {
    match n {
        PlaceNode::Block(b) => Some(&b.name),
        PlaceNode::Frame(f) => Some(&f.name),
        PlaceNode::Frontend(_) => None,
    }
}

/// The names of the children of one frame: a name is not empty, one name stands once.
fn names(frame: &str, kids: &[Item<PlaceNode>], out: &mut Problems) {
    let mut seen: Vec<&str> = Vec::new();
    for k in kids {
        let Some(name) = child_name(&k.v) else {
            continue;
        };
        if name.as_deref().is_some_and(str::is_empty) {
            out.push(
                Coded::new(LayoutCode::PlaceNameInvalid)
                    .with_text("elem", elem(k).to_string())
                    .with_text("frame", frame.to_string())
                    .with_text("place", k.v.place().to_string()),
            );
        }
        if let Some(n) = name.as_deref().filter(|n| !n.is_empty()) {
            if seen.contains(&n) {
                out.push(
                    Coded::new(LayoutCode::PlaceNameTwice)
                        .with_text("elem", elem(k).to_string())
                        .with_text("frame", frame.to_string())
                        .with_text("name", n.to_string()),
                );
            }
            seen.push(n);
        }
    }
}

/// K8: one id names one element of a page, whatever its kind and depth. The same id twice in one kind is already `elem-twice` from
/// the walk; here the same id on different kinds (a block and a frame, a frame and an attribute) is reported.
fn page_ids(p: &PageDoc, out: &mut Problems) {
    fn go(items: &[Item<PlaceNode>], seen: &mut HashMap<String, ElemKind>, out: &mut Problems) {
        for i in items {
            match &i.v {
                // frontend ids: see `check_frontend` (one id per layout, not per page)
                PlaceNode::Frontend(_) => {}
                PlaceNode::Block(b) => {
                    note(i.elem.as_ref(), ElemKind::Block, seen, out);
                    attr_ids(&b.set, seen, out);
                }
                PlaceNode::Frame(f) => {
                    note(i.elem.as_ref(), ElemKind::Frame, seen, out);
                    attr_ids(&f.set, seen, out);
                    go(&f.children, seen, out);
                }
            }
        }
    }
    let mut seen = HashMap::new();
    go(&p.places, &mut seen, out);
}

fn attr_ids(set: &[Item<AttrDoc>], seen: &mut HashMap<String, ElemKind>, out: &mut Problems) {
    for a in set {
        note(a.elem.as_ref(), ElemKind::Attr, seen, out);
    }
}

fn note(
    id: Option<&ElemId>,
    kind: ElemKind,
    seen: &mut HashMap<String, ElemKind>,
    out: &mut Problems,
) {
    let Some(id) = id else { return };
    if let Some(first) = seen.insert(id.as_str().to_owned(), kind)
        && first != kind
    {
        out.push(
            Coded::new(LayoutCode::ElemTwice)
                .with_text("elem", id.as_str().to_string())
                .with_text("kind", kind.as_str().to_string()),
        );
    }
}

/// K20, non-blocking: `set` keys of blocks and frames that the catalog does not list in their `sets`. Yellow, never red: the
/// host still shows the page; the notice says which key was ignored. The catalog says nothing about a node (`None`): no notice.
pub(crate) fn set_warnings(doc: &LayoutDoc, catalog: &dyn CatalogRules) -> Problems {
    fn check(name: &str, set: &[Item<AttrDoc>], c: &dyn CatalogRules, out: &mut Problems) {
        let Some(allowed) = c.sets_of(name) else {
            return;
        };
        for a in set.iter().filter(|a| !allowed.contains(&a.v.name)) {
            out.push(
                Coded::new(LayoutCode::SetUnknown)
                    .with_text("elem", elem(a).to_string())
                    .with_text("name", a.v.name.clone())
                    .with_text("owner", name.to_string()),
            );
        }
    }
    fn go(items: &[Item<PlaceNode>], c: &dyn CatalogRules, out: &mut Problems) {
        for i in items {
            match &i.v {
                PlaceNode::Block(b) => check(&b.block, &b.set, c, out),
                PlaceNode::Frame(f) => {
                    check(&f.frame, &f.set, c, out);
                    go(&f.children, c, out);
                }
                PlaceNode::Frontend(_) => {} // no `set`
            }
        }
    }
    let mut out = Vec::new();
    for p in &doc.pages {
        for b in &p.v.blocks {
            check(&b.v.block, &b.v.set, catalog, &mut out);
        }
        go(&p.v.places, catalog, &mut out);
    }
    out
}
