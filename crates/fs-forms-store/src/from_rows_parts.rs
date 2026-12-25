//! Rows of actions and views back to the raw description (the flat parts of a layout).
//!
//! Pattern: Adapter (rows to model).

use fs_forms_layout::{ActionDoc, ActionTarget, Item, LayoutCode, OrderDoc, ViewDoc, Words};
use fs_kernel_types::coded::Coded;
use fs_kernel_types::{BasicValue, CheckedName, Reference, WorkflowName};

use crate::from_rows::{each, item, same};
use crate::rows::Rows;
use crate::tables as t;

/// A stored reference that is no absolute IRI any more: the rows were changed behind the store's back.
fn broken_reference(table: &str, problems: &mut Vec<Coded<LayoutCode>>) {
    broken_row(
        table,
        "a stored reference or workflow name is invalid",
        problems,
    );
}

/// A stored value that no longer reads: named, never replaced by a default without a word.
fn broken_row(table: &str, what: &str, problems: &mut Vec<Coded<LayoutCode>>) {
    problems.push(
        Coded::new(LayoutCode::StoreBroken)
            .with_text("file", "forms.db")
            .with_text("cause", "rows")
            .with_text("detail", format!("{table}: {what}")),
    );
}

pub(crate) fn actions(
    rows: &Rows,
    id: &str,
    problems: &mut Vec<Coded<LayoutCode>>,
) -> Vec<Item<ActionDoc>> {
    let mut list: Vec<_> = each(rows, &t::ACTION).filter(|r| same(r, id)).collect();
    list.sort_by_key(|r| r.int("action"));
    list.iter()
        .map(|r| {
            let target = match (r.uint("source"), r.text("command"), r.text("workflow")) {
                (Some(source), Some(command), _) => ActionTarget::Command { source, command },
                (_, _, w) => {
                    if let Ok(w) = WorkflowName::parse(&w.unwrap_or_default()) {
                        ActionTarget::Workflow(w)
                    } else {
                        broken_reference("forms_action", problems);
                        ActionTarget::Command {
                            source: 0,
                            command: String::new(),
                        }
                    }
                }
            };
            let trigger = r.text("trigger").and_then(|w| Words::from_word(&w));
            if trigger.is_none() {
                broken_row(
                    "forms_action",
                    "the stored trigger is missing or unknown",
                    problems,
                );
            }
            let at = r.text("at").and_then(|e| {
                let parsed = fs_forms_layout::ElemId::parse(&e).ok();
                if parsed.is_none() {
                    broken_row("forms_action", "the stored `at` is no element id", problems);
                }
                parsed
            });
            let a = ActionDoc {
                trigger: trigger.unwrap_or(fs_forms_layout::Trigger::Button),
                at,
                target,
                confirm: r.text("confirm").and_then(|w| Words::from_word(&w)),
            };
            item(r, a)
        })
        .collect()
}

pub(crate) fn views(
    rows: &Rows,
    id: &str,
    problems: &mut Vec<Coded<LayoutCode>>,
) -> Vec<Item<ViewDoc>> {
    let mut list: Vec<_> = each(rows, &t::VIEW).filter(|r| same(r, id)).collect();
    list.sort_by_key(|r| (r.text("view"), r.text("owner")));
    list.iter()
        .map(|v| {
            let (name, owner) = (v.text("view"), v.text("owner"));
            let mut ord: Vec<_> = each(rows, &t::VIEW_ORDER)
                .filter(|o| same(o, id) && o.text("view") == name && o.text("owner") == owner)
                .collect();
            ord.sort_by_key(|o| o.int("seq"));
            let orders = ord
                .iter()
                .map(|o| {
                    let d = OrderDoc {
                        by: o
                            .text("by")
                            .and_then(|w| Words::from_word(&w))
                            .unwrap_or(fs_forms_layout::OrderBy::Field),
                        name: o.text("name").unwrap_or_default(),
                        descending: o.int("descending") == Some(1),
                    };
                    item(o, d)
                })
                .collect();
            let doc = ViewDoc {
                view: name.unwrap_or_default(),
                owner: owner.filter(|o| !o.is_empty()).and_then(|o| {
                    if let Ok(o) = Reference::parse(&o) {
                        Some(o)
                    } else {
                        broken_reference("forms_view", problems);
                        None
                    }
                }),
                block: v.text("block"),
                grouping: v.text("grouping"),
                orders,
                filter: None,
                search_kind: v.text("search_kind"),
            };
            item(v, doc)
        })
        .collect()
}
