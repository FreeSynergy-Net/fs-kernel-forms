//! The block catalog of the contract (`fs-components-catalog`, A5 C2) as the rules the layout check asks (`CatalogRules`):
//! which blocks and slots exist, which places a frame declares, which attribute names a block takes.
//!
//! Pattern: Adapter (the catalog's `BlockCatalog` in, the `CatalogRules` Strategy of `fs-forms-layout` out). The contract names
//! CLASSES a place takes (`command`, `form`, `frame`, `value`, `any`), the layout check compares NAMES; the adapter turns each class
//! into the names of the blocks of that class, read from the catalog (no table of block names here):
//! `frame` = the block holds places; `value` = it draws a field (`renders`); `command` = it has a command slot and no records slot;
//! `form` = it draws forms or has a records slot; `any` = no limit (an empty list).

use fs_components_catalog::{BlockCatalog, BlockSpec, Max, Slot, SlotKind, Takes};
use fs_components_core::form_write::trigger::{ACTIVATE, OPEN};
use fs_forms_layout::{CatalogRules, PlaceRule};

use crate::block_input::{COLUMNS, ROWS};

/// The blocks whose rows report `open` (fs-kernel-components 0.11.0). A stand-in: it goes once the contract declares the slot.
const REPORT_OPEN: [&str; 4] = ["grid", "table", "tree", "tile-grid"];

/// The rules of one catalog.
#[derive(Clone, Copy, Debug)]
pub struct ContractRules<'a>(pub &'a BlockCatalog);

fn is_of_class(b: &BlockSpec, class: Takes) -> bool {
    let kind = |k: SlotKind| b.accepts.iter().any(|s| s.kind == k);
    match class {
        Takes::Frame => !b.places.is_empty(),
        Takes::Value => b.renders.is_some(),
        Takes::Command => kind(SlotKind::Command) && !kind(SlotKind::Records),
        Takes::Form => !b.forms.is_empty() || kind(SlotKind::Records),
        Takes::Any => true,
    }
}

impl ContractRules<'_> {
    /// The slot `slot` of `block`. The rows of [`REPORT_OPEN`] also report `open` (double click, Ctrl+Enter), with the arguments of
    /// `activate`, although the contract does not list it yet.
    fn slot_of(&self, block: &str, slot: &str) -> Option<&Slot> {
        let b = self.0.block(block)?;
        b.slot(slot).or_else(|| {
            b.slot(ACTIVATE)
                .filter(|_| slot == OPEN && REPORT_OPEN.contains(&block))
        })
    }

    /// The names a place takes: empty = anything (`any`, or a class this reader does not know).
    fn names(self, takes: &[Takes]) -> Vec<String> {
        if takes.iter().any(|t| matches!(t, Takes::Any)) {
            return Vec::new();
        }
        let mut out: Vec<String> = self
            .0
            .iter()
            .filter(|b| takes.iter().any(|t| is_of_class(b, *t)))
            .map(|b| b.name.clone())
            .collect();
        out.sort();
        out.dedup();
        out
    }
}

impl CatalogRules for ContractRules<'_> {
    fn block_known(&self, block: &str) -> bool {
        self.0.block(block).is_some()
    }

    fn slot_known(&self, block: &str, slot: &str) -> bool {
        self.slot_of(block, slot).is_some()
    }

    fn slot_repeat(&self, block: &str, slot: &str) -> u32 {
        self.slot_of(block, slot).map_or(0, |s| s.repeat)
    }

    fn command_args(&self, block: &str, slot: &str) -> Option<Vec<String>> {
        self.slot_of(block, slot)
            .filter(|s| s.kind == SlotKind::Command)
            .map(|s| s.args.clone())
    }

    fn places_of(&self, frame: &str) -> Option<Vec<PlaceRule>> {
        let b = self.0.block(frame)?;
        // a block without `places` says nothing: no place is checked (the flat pages of before)
        if b.places.is_empty() {
            return None;
        }
        Some(
            b.places
                .iter()
                .map(|p| PlaceRule {
                    place: p.place.clone(),
                    takes: self.names(&p.takes),
                    min: p.min,
                    max: match p.max {
                        Max::Count(n) => n,
                        Max::Many => u32::MAX,
                    },
                })
                .collect(),
        )
    }

    fn sets_of(&self, name: &str) -> Option<Vec<String>> {
        let b = self.0.block(name)?;
        let mut sets = b.sets.clone();
        // the switch the host itself reads for every block that draws rows (`block_input`)
        if b.forms.iter().any(|f| f.name() == ROWS) {
            sets.push(COLUMNS.to_owned());
        }
        Some(sets)
    }
}

impl crate::blocks::Blocks {
    /// The rules of the contract this build is made with (what a layout check against the real catalog asks).
    #[must_use]
    pub fn rules() -> ContractRules<'static> {
        ContractRules(crate::blocks::contract())
    }
}
