//! A slot report of a placed block, carried to the command the description binds to it.
//!
//! A block that draws (canvas, board, kanban, timeline) names a SLOT word (`move`, `create` ...) and the named TEXT arguments of what
//! happened (`id`, `x`, `kind`, `x1` ...). [`SlotCommands`] hands that to the gate of the place ([`FormWrite::fire`]): the gate finds the
//! `[[action]]` / `[[page.place.bind]]` row of (this place, this slot), checks the arguments against the parameters the module DECLARES
//! (`form-write-unknown{field}`, `form-write-missing{field}`), sends the record id and the revision the window last read, and answers.
//! This file adds only the answer in the words of an owner port: [`SlotAnswer`]. No slot, command or argument name is known here; the
//! slot-to-command table is the description. Decimals travel as the text the block gave, never as a float.
//!
//! The answer maps to the `Told` of the components (`Yes` / `No(reason)` / `NotYet`) by the caller: the public way from a
//! `WriteRefused` to a `Reason` is not exported by fs-components yet (card: `Reason::of_write` public, additive).
//!
//! Not here: the canvas owner port (`fs_components_canvas::Binding`, C4), the kinds of frames (a form channel of the module), drawing.
//!
//! Pattern: Adapter – slot report in, the firing of the bound action out, the answer in the words of the owner port.

use std::sync::Arc;

use fs_components_core::form_write::{
    FormWrite, GESTURE_AMBIGUOUS, GESTURE_UNBOUND, Gesture, WriteArg, WriteDone, WriteRefused,
    WriteValue,
};

use crate::write::conflict::conflict_code;

/// Refusals that say "the module cannot answer yet" (not reachable): the owner shows it as pending, nothing is lost.
const PENDING: &[&str] = &["host-notice-data-unreachable"];

/// Pattern: Value Object (Builder) – what happened at a slot: the word, the record it is about (the drawing) and the named text arguments.
#[derive(Clone, Debug)]
pub struct SlotReport {
    slot: String,
    record: Option<String>,
    args: Vec<WriteArg>,
}

impl SlotReport {
    /// A report of `slot` without a record or arguments.
    #[must_use]
    pub fn new(slot: &str) -> Self {
        Self {
            slot: slot.to_owned(),
            record: None,
            args: Vec::new(),
        }
    }

    /// The record (the drawing) the report is about: its id and the revision the window read go with the call.
    #[must_use]
    pub fn about(mut self, record: &str) -> Self {
        self.record = Some(record.to_owned());
        self
    }

    /// One named text argument, kept exactly as given (a decimal stays its text).
    #[must_use]
    pub fn with(mut self, name: &str, text: &str) -> Self {
        self.args.push(WriteArg {
            name: name.to_owned(),
            value: WriteValue::Text(text.to_owned()),
        });
        self
    }
}

/// Pattern: Value Object – why a report was not carried out.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SlotRefusal {
    refused: WriteRefused,
}

impl SlotRefusal {
    /// The refusal as the gate or the module gave it (code and parameters).
    #[must_use]
    pub fn refused(&self) -> &WriteRefused {
        &self.refused
    }

    /// No row of the description binds the slot here (or the module binds nothing to it): the owner has no say.
    #[must_use]
    pub fn is_unbound(&self) -> bool {
        [GESTURE_UNBOUND, GESTURE_AMBIGUOUS].contains(&self.refused.code.as_str())
    }

    /// The record changed since the window read it: nothing was changed, the window must read it again.
    #[must_use]
    pub fn is_stale(&self) -> bool {
        self.refused.code == conflict_code()
    }
}

/// Pattern: Value Object – the answer to a report, in the three words of the owner port.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SlotAnswer {
    /// Done; carries what the module made (the new record, if any).
    Yes(WriteDone),
    /// Refused; nothing changed.
    No(SlotRefusal),
    /// The module cannot answer yet (not reachable): never a stale revision (that is `No` with [`SlotRefusal::is_stale`]).
    NotYet,
}

/// Pattern: Adapter (see the file) over the Port [`FormWrite`] of the place.
#[derive(Clone)]
pub struct SlotCommands {
    place: Arc<dyn FormWrite>,
}

impl SlotCommands {
    /// Over the gate of the place the block stands in.
    #[must_use]
    pub fn new(place: Arc<dyn FormWrite>) -> Self {
        Self { place }
    }

    /// Carry the report out: ONE call per bound action, or the named refusal; never a panic.
    #[must_use]
    pub fn tell(&self, report: &SlotReport) -> SlotAnswer {
        match self.place.fire(
            Gesture::new(&report.slot),
            report.record.as_deref(),
            &report.args,
        ) {
            Ok(done) => SlotAnswer::Yes(done),
            Err(refused) if PENDING.contains(&refused.code.as_str()) => SlotAnswer::NotYet,
            Err(refused) => SlotAnswer::No(SlotRefusal { refused }),
        }
    }
}
