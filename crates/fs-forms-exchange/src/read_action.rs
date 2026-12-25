//! One action of a description (and the `with` table of an `insert` op): its trigger, its one target and its reference.
//!
//! Pattern: Adapter (tree to model) with a collecting error list.

use fs_forms_layout::{ActionDoc, ActionTarget};
use fs_kernel_types::{BasicValue, CheckedName, Reference, WorkflowName};

use crate::fields::{Ctx, Fields};
use crate::keys::action as k;
use crate::read::word;

/// The keys of one action (also the `with` table of an `insert` op).
pub(crate) fn action(f: &mut Fields<'_>, cx: &mut Ctx<'_>) -> ActionDoc {
    let trigger = word(f, cx, k::TRIGGER).unwrap_or(fs_forms_layout::Trigger::Button);
    let open = f.str(cx, k::OPEN);
    let (source, command, workflow) = (
        f.uint(cx, k::SOURCE),
        f.str(cx, k::COMMAND),
        f.str(cx, k::WORKFLOW),
    );
    if open.is_some() && (source.is_some() || command.is_some() || workflow.is_some()) {
        cx.bad("key-twice", k::OPEN); // one target per action
    }
    let target = match (source, command, workflow, open) {
        (_, _, _, Some(text)) => open_target(&text, cx),
        (Some(source), Some(command), _, _) => ActionTarget::Command { source, command },
        (_, _, Some(w), _) => {
            workflow_name(cx, &w).map_or_else(unread_target, ActionTarget::Workflow)
        }
        _ => {
            cx.bad("key-missing", "action");
            unread_target()
        }
    };
    let at = f
        .str(cx, k::AT)
        .and_then(|s| match fs_forms_layout::ElemId::parse(&s) {
            Ok(e) => Some(e),
            Err(c) => {
                cx.errs
                    .push(c.with_text("line", cx.line_of(&s).to_string()));
                None
            }
        });
    ActionDoc {
        trigger,
        at,
        target,
        confirm: word(f, cx, k::CONFIRM),
    }
}

/// A reference read from text; what is no absolute IRI is a problem of the file (the doc is dropped, so the value never shows).
pub(crate) fn reference(cx: &mut Ctx<'_>, text: &str) -> Option<Reference> {
    Reference::parse(text).map_or_else(
        |_| {
            cx.bad("reference-invalid", text);
            None
        },
        Some,
    )
}

/// A workflow name read from text; an IRI or any other text that is no name is a problem of the file.
fn workflow_name(cx: &mut Ctx<'_>, text: &str) -> Option<WorkflowName> {
    WorkflowName::parse(text).map_or_else(
        |_| {
            cx.bad("workflow-invalid", text);
            None
        },
        Some,
    )
}

/// The target of an action that could not be read: its problem is already recorded, so the doc is dropped.
fn unread_target() -> ActionTarget {
    ActionTarget::Command {
        source: 0,
        command: String::new(),
    }
}

/// `open = "<elem>"`: the id of a frontend node (that it exists is a check of the layout, not of the reader).
fn open_target(text: &str, cx: &mut Ctx<'_>) -> ActionTarget {
    match fs_forms_layout::ElemId::parse(text) {
        Ok(elem) => ActionTarget::Open { elem },
        Err(c) => {
            cx.errs
                .push(c.with_text("line", cx.line_of(text).to_string()));
            unread_target()
        }
    }
}
