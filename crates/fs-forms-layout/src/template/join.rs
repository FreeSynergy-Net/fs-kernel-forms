//! Two templates in one: a fill that names several templates gets them joined in the order of its `uses`. The second template is
//! appended to the first (its lists after the lists of the first, its source numbers moved behind the sources of the first), a word
//! that both declare is ONE word with one value in the fill, and an element id that both use is refused.
//!
//! Pattern: Prototype (the first template is copied, the next ones are copied into the copy); no new mechanism for the words.

use std::collections::HashSet;

use crate::codes::LayoutCode;
use crate::doc::{ActionTarget, Item, LayoutDoc, MenuDoc};
use crate::ids::{ElemId, ElemKind};
use crate::walk::walk;
use fs_kernel_types::coded::Coded;

use super::Template;

impl Template {
    /// This template with `next` appended: the lists (requires, sources, menu, pages, actions, views, texts) of `next` follow the
    /// lists of this one; the source numbers inside `next` (a block, a binding, a menu line, an action) count from the first source
    /// of `next`, so they move behind the sources of this template. Head (`exec`, title, style), id and version stay those of this
    /// template. A word declared by both is declared once.
    ///
    /// # Errors
    /// `fill-element-twice` for the first element id (of the same kind) that both templates use.
    pub fn join(&self, next: &Template) -> Result<Template, Coded<LayoutCode>> {
        let mut doc = self.doc.clone();
        let mut more = next.doc.clone();
        let mine = elems(&mut doc);
        if let Some((kind, id)) = elems(&mut more).into_iter().find(|e| mine.contains(e)) {
            return Err(Coded::new(LayoutCode::FillElementTwice)
                .with_text("elem", id.as_str().to_owned())
                .with_text("kind", kind.as_str().to_owned())
                .with_text("template", next.id.to_string())
                .with_text("line", 0.to_string()));
        }
        move_sources(
            &mut more,
            u32::try_from(doc.sources.len()).unwrap_or(u32::MAX),
        );
        doc.requires.append(&mut more.requires);
        doc.sources.append(&mut more.sources);
        doc.menu.append(&mut more.menu);
        doc.pages.append(&mut more.pages);
        doc.actions.append(&mut more.actions);
        doc.views.append(&mut more.views);
        doc.messages.append(&mut more.messages);
        let mut params = self.params.clone();
        params.extend(
            next.params
                .iter()
                .filter(|p| !self.declares(p.name()))
                .cloned(),
        );
        Ok(Template {
            id: self.id.clone(),
            doc,
            version: self.version.clone(),
            params,
        })
    }
}

/// Every element id of the description with its kind.
fn elems(doc: &mut LayoutDoc) -> HashSet<(ElemKind, ElemId)> {
    let mut out = HashSet::new();
    walk(doc, &mut |v| {
        if let Some(e) = v.elem.as_ref() {
            out.insert((v.kind, e.clone()));
        }
    });
    out
}

/// Adds `by` to every source number of the description (0 stays: it names no source).
fn move_sources(doc: &mut LayoutDoc, by: u32) {
    let up = |n: &mut u32| {
        if *n > 0 {
            *n += by;
        }
    };
    for p in &mut doc.pages {
        for leaf in p.v.leaves_mut() {
            leaf.v.source.iter_mut().for_each(up);
            for b in &mut leaf.v.bindings {
                b.v.source.iter_mut().for_each(up);
            }
        }
    }
    for a in &mut doc.actions {
        if let ActionTarget::Command { source, .. } = &mut a.v.target {
            up(source);
        }
    }
    menu_sources(&mut doc.menu, by);
}

fn menu_sources(list: &mut [Item<MenuDoc>], by: u32) {
    for m in list {
        if let Some((n, _)) = &mut m.v.command
            && *n > 0
        {
            *n += by;
        }
        menu_sources(&mut m.v.children, by);
    }
}
