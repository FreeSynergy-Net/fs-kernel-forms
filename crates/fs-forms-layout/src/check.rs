//! Layer 1 to layer 2, offline (no provider needed): all problems at once, never only the first, each with its element or line.
//!
//! Pattern: Template method: the checks run in a fixed order; each check is a small function that only appends problems.

use std::collections::HashSet;

use crate::check_actions::check_actions;
use crate::check_frontend::check_frontends;
use crate::check_kinds::check_form_by_kind;
use crate::check_places::check_tree;
use crate::check_sources::check_binding_sources;
use crate::check_vault::check_vault_words;
use crate::codes::LayoutCode;
use crate::doc::{BindingDoc, Item, LayoutDoc};
use crate::ids::{ElemId, ElemKind};
use crate::layout::{FORMAT_KNOWN, Layout};
use crate::limits::{Limits, Technical};
use crate::rules::doc_rules;
use crate::walk::{menu_depth, walk};
use fs_kernel_types::BasicValue;
use fs_kernel_types::coded::Coded;

type Problems = Vec<Coded<LayoutCode>>;

/// What the check needs to know of the component catalog (stand-in for `fs-components-catalog` until it lands).
pub trait CatalogRules {
    /// Is this block in the catalog?
    fn block_known(&self, block: &str) -> bool;
    /// Does the block have this slot?
    fn slot_known(&self, block: &str, slot: &str) -> bool;
    /// How many bindings the slot takes (`repeat`, 1..=16); `nth` must be below it.
    fn slot_repeat(&self, block: &str, slot: &str) -> u32;
    /// The `args` of a COMMAND slot (the names of the values a gesture carries; may be empty); `None` = the slot is no command slot. The
    /// default is `None` (nothing is a command slot).
    fn command_args(&self, _block: &str, _slot: &str) -> Option<Vec<String>> {
        None
    }
    /// The places a frame declares (K4, K6); `None` = the catalog says nothing, so no place is checked. The default is `None`.
    fn places_of(&self, _frame: &str) -> Option<Vec<PlaceRule>> {
        None
    }
    /// The `set` keys a block or frame accepts (K20); `None` = the catalog says nothing, so no key is checked. The default is `None`.
    fn sets_of(&self, _name: &str) -> Option<Vec<String>> {
        None
    }
}

/// One place of a frame as the catalog declares it. Pattern: Value Object.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PlaceRule {
    /// Name of the place.
    pub place: String,
    /// Names of the blocks and frames the place takes; empty = anything.
    pub takes: Vec<String>,
    /// Fewest children.
    pub min: u32,
    /// Most children.
    pub max: u32,
}

/// A catalog that knows everything; for tests and for checks that must not depend on a catalog.
#[derive(Clone, Copy, Debug, Default)]
pub struct OpenCatalog;
impl CatalogRules for OpenCatalog {
    fn block_known(&self, _: &str) -> bool {
        true
    }
    fn slot_known(&self, _: &str, _: &str) -> bool {
        true
    }
    fn slot_repeat(&self, _: &str, _: &str) -> u32 {
        Technical::NTH_MAX
    }
    fn command_args(&self, _: &str, _: &str) -> Option<Vec<String>> {
        Some(Vec::new())
    }
}

impl LayoutDoc {
    /// Layer 1 to layer 2. Format 1 gets natural element ids; format 2 needs them.
    ///
    /// # Errors
    /// Every problem found, as codes with parameters.
    pub fn check(
        mut self,
        catalog: &dyn CatalogRules,
        limits: &Limits,
    ) -> Result<Layout, Problems> {
        let mut out: Problems = Vec::new();
        if self.format == 0 {
            out.push(
                Coded::new(LayoutCode::FormatInvalid).with_text("found", self.format.to_string()),
            );
        } else if self.format > FORMAT_KNOWN {
            out.push(
                Coded::new(LayoutCode::FormatNewer)
                    .with_text("found", self.format.to_string())
                    .with_text("known", FORMAT_KNOWN.to_string()),
            );
        }
        if !out.is_empty() {
            return Err(out);
        }
        let count = self.fill_elems(&mut out);
        self.canonical_order();
        if count > limits.elements_max as usize {
            out.push(
                Coded::new(LayoutCode::TooMany)
                    .with_text("what", "elements")
                    .with_text("max", limits.elements_max.to_string())
                    .with_text("by", limits.by.elements.as_str().to_string()),
            );
        }
        if menu_depth(&self.menu) > limits.menu_depth_max {
            out.push(
                Coded::new(LayoutCode::TooMany)
                    .with_text("what", "menu-depth")
                    .with_text("max", limits.menu_depth_max.to_string())
                    .with_text("by", limits.by.menu_depth.as_str().to_string()),
            );
        }
        self.check_names(catalog, &mut out);
        for p in &self.pages {
            check_tree(p, catalog, limits, &mut out);
        }
        check_frontends(&self, &mut out);
        check_actions(&self, catalog, &mut out);
        check_form_by_kind(&self, &mut out);
        check_vault_words(&self, &mut out);
        doc_rules(&self, limits, &mut out);
        if out.is_empty() {
            Ok(Layout::from_checked(self))
        } else {
            Err(out)
        }
    }

    /// Sets natural ids (format 1), reports missing and doubled ids, zeroes the lines; returns the element count.
    fn fill_elems(&mut self, out: &mut Problems) -> usize {
        let format = self.format;
        let mut seen: HashSet<(ElemKind, ElemId)> = HashSet::new();
        let mut count = 0;
        walk(self, &mut |v| {
            count += 1;
            if v.elem.is_none() {
                if format >= 2 && v.kind != ElemKind::Attr {
                    out.push(
                        Coded::new(LayoutCode::ElemMissing)
                            .with_text("line", (*v.line).to_string()),
                    );
                } else {
                    let parts: Vec<&str> = v.parts.iter().map(String::as_str).collect();
                    *v.elem = Some(ElemId::natural(v.kind, &parts));
                }
            }
            if let Some(e) = v
                .elem
                .as_ref()
                .filter(|e| !seen.insert((v.kind, (*e).clone())))
            {
                out.push(
                    Coded::new(LayoutCode::ElemTwice)
                        .with_text("elem", e.as_str().to_string())
                        .with_text("kind", v.kind.as_str().to_string()),
                );
            }
            *v.line = 0;
        });
        count
    }

    /// Lists whose order is not part of the meaning get their canonical order: bindings by (slot, nth), messages by (key, lang),
    /// views by (view, owner). The table has no sequence column for them and the exchange file writes them this way.
    fn canonical_order(&mut self) {
        for p in &mut self.pages {
            for b in p.v.leaves_mut() {
                b.v.bindings.sort_by(|x, y| {
                    (x.v.slot.as_bytes(), x.v.nth).cmp(&(y.v.slot.as_bytes(), y.v.nth))
                });
            }
        }
        self.messages.sort_by(|x, y| {
            (x.v.key.as_bytes(), x.v.lang.as_bytes())
                .cmp(&(y.v.key.as_bytes(), y.v.lang.as_bytes()))
        });
        self.views.sort_by(|x, y| {
            (
                x.v.view.as_bytes(),
                x.v.owner.as_ref().map(BasicValue::canonical),
            )
                .cmp(&(
                    y.v.view.as_bytes(),
                    y.v.owner.as_ref().map(BasicValue::canonical),
                ))
        });
    }

    fn check_names(&self, catalog: &dyn CatalogRules, out: &mut Problems) {
        let mut pages = HashSet::new();
        for p in &self.pages {
            if !pages.insert(p.v.page.as_str()) {
                out.push(
                    Coded::new(LayoutCode::KeyTwice)
                        .with_text("kind", "page")
                        .with_text("key", p.v.page.to_string()),
                );
            }
            let mut places = HashSet::new();
            // Only the flat list must have one block per place; in the tree several children may share a place (check K8: F2).
            for b in &p.v.blocks {
                if !places.insert(b.v.place.as_str()) {
                    out.push(
                        Coded::new(LayoutCode::KeyTwice)
                            .with_text("kind", "block")
                            .with_text("key", format!("{}/{}", p.v.page, b.v.place).to_string()),
                    );
                }
            }
            for b in p.v.leaves() {
                let elem = b.elem.as_ref().map_or("", ElemId::as_str);
                if catalog.block_known(&b.v.block) {
                    check_bindings(&b.v.block, &b.v.bindings, catalog, out);
                    check_binding_sources(&b.v.bindings, self.sources.len(), out);
                } else {
                    out.push(
                        Coded::new(LayoutCode::BlockUnknown)
                            .with_text("elem", elem.to_string())
                            .with_text("block", b.v.block.to_string()),
                    );
                }
            }
        }
    }
}

fn check_bindings(
    block: &str,
    list: &[Item<BindingDoc>],
    catalog: &dyn CatalogRules,
    out: &mut Problems,
) {
    let mut used: HashSet<(&str, u32)> = HashSet::new();
    for b in list {
        let elem = b.elem.as_ref().map_or("", ElemId::as_str);
        let bad = |cause: &str| {
            Coded::new(LayoutCode::BindingInvalid)
                .with_text("elem", elem.to_string())
                .with_text("cause", cause.to_string())
        };
        if !catalog.slot_known(block, &b.v.slot) {
            out.push(bad("slot-unknown"));
        } else if b.v.nth < Technical::NTH_MAX && b.v.nth >= catalog.slot_repeat(block, &b.v.slot) {
            out.push(bad("bound-twice")); // more bindings than the slot's repeat
        }
        if b.v.nth >= Technical::NTH_MAX {
            out.push(
                Coded::new(LayoutCode::TooMany)
                    .with_text("what", "binding-nth")
                    .with_text("max", Technical::NTH_MAX.to_string())
                    .with_text("by", "technical")
                    .with_text("elem", elem.to_string()),
            );
        }
        if !used.insert((b.v.slot.as_str(), b.v.nth)) {
            out.push(
                Coded::new(LayoutCode::KeyTwice)
                    .with_text("kind", "binding")
                    .with_text("key", format!("{}/{}", b.v.slot, b.v.nth).to_string()),
            );
        }
    }
}
