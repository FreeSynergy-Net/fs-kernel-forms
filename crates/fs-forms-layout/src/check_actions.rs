//! The check of the gestures an `[[action]]` binds: with `at` the trigger is the NAME of a command slot of the block at that place
//! (`drop`, `menu`, `quick-add`, `activate`, `cell-edited`, `row-add-requested`, `card-placed`), so the place must exist and hold a block, the block must have the slot, the slot must be a
//! command slot, and no more actions may be bound to it than its `repeat`. Without `at` only the triggers of the page remain (`button`,
//! `key`, `submit`); a gesture has no place then and is refused. Offline: the catalog is enough, no provider is asked.
//!
//! Pattern: Specification (one pure rule set over actions and catalog); the catalog is the Strategy [`CatalogRules`].

use std::collections::{HashMap, HashSet};

use crate::check::CatalogRules;
use crate::codes::LayoutCode;
use crate::doc::{ActionTarget, LayoutDoc, Trigger};
use crate::ids::ElemId;
use crate::words::Words;
use fs_kernel_types::coded::Coded;

type Problems = Vec<Coded<LayoutCode>>;

fn bad(elem: &str, cause: &str) -> Coded<LayoutCode> {
    Coded::new(LayoutCode::ActionInvalid)
        .with_text("elem", elem.to_string())
        .with_text("cause", cause.to_string())
}

/// The triggers a page has itself (no command slot behind them).
fn of_the_page(t: Trigger) -> bool {
    matches!(t, Trigger::Button | Trigger::Key | Trigger::Submit)
}

/// Runs the rule on every action; only appends problems.
pub(crate) fn check_actions(doc: &LayoutDoc, catalog: &dyn CatalogRules, out: &mut Problems) {
    // block name by element id of its place, all pages
    let blocks: HashMap<&ElemId, &str> = doc
        .pages
        .iter()
        .flat_map(|p| p.v.leaves())
        .filter_map(|l| l.elem.as_ref().map(|e| (e, l.v.block.as_str())))
        .collect();
    let mut used: HashMap<(&ElemId, Trigger), u32> = HashMap::new();
    // (place, slot, command) already bound once: a second action for the same command at the same slot cannot be told apart when the
    // reader picks that entry (the write gate refuses it as `gesture-ambiguous`), so it is refused at load
    let mut named: HashSet<(&ElemId, Trigger, &str)> = HashSet::new();
    for a in &doc.actions {
        let elem = a.elem.as_ref().map_or("", ElemId::as_str);
        let Some(at) = &a.v.at else {
            if !of_the_page(a.v.trigger) {
                out.push(
                    bad(elem, "at-missing").with_text("trigger", a.v.trigger.word().to_string()),
                );
            }
            continue;
        };
        let slot = a.v.trigger.word();
        let Some(block) = blocks.get(at) else {
            out.push(bad(elem, "at-unknown").with_text("at", at.as_str().to_string()));
            continue;
        };
        if !catalog.block_known(block) {
            continue; // reported as `block-unknown` by the names check
        }
        if !catalog.slot_known(block, slot) {
            out.push(
                bad(elem, "slot-unknown")
                    .with_text("block", (*block).to_string())
                    .with_text("slot", slot.to_string()),
            );
        } else if catalog.command_args(block, slot).is_none() {
            out.push(
                bad(elem, "slot-not-command")
                    .with_text("block", (*block).to_string())
                    .with_text("slot", slot.to_string()),
            );
        } else {
            let n = used.entry((at, a.v.trigger)).or_default();
            *n += 1;
            if *n > catalog.slot_repeat(block, slot) {
                out.push(
                    bad(elem, "repeat-exceeded")
                        .with_text("block", (*block).to_string())
                        .with_text("slot", slot.to_string()),
                );
            }
            if let ActionTarget::Command { command, .. } = &a.v.target
                && !named.insert((at, a.v.trigger, command.as_str()))
            {
                out.push(
                    bad(elem, "action-ask-ambiguous")
                        .with_text("slot", slot.to_string())
                        .with_text("command", command.clone()),
                );
            }
        }
    }
}
