//! Why a greyed line of the program menu is grey, in words: the command's own optional text (`<label id>.grey`, for example
//! `catalog.cmd.package-update.grey`, read through the module words like the label) first; else the shared text of the CAUSE: nothing
//! is selected (`menu-disabled-needs-selection`), the person may not run the command here (`menu-disabled-no-right`), or nothing is
//! connected yet (`host-menu-coming-why`). The host invents no sentence: every text is a word of the module or of the host files.
//! The reason is the tooltip of the line (`MenuEntry::disabled_because`): the shown line, under the pointer or the focus.
//!
//! Pattern: Specification (the facts decide the cause) over Value Object (`Cause`).

use fs_components_mf2::Mf2Texts;

use super::{Click, chosen_record, form_for};
use crate::view::MenuItem;

/// What keeps a line of the program menu grey.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Cause {
    /// The line works on a selection and nothing is selected.
    NeedsSelection,
    /// No page of the source lets the person run the command (with the selection, if the line has one).
    NoRight,
    /// Described, but nothing is connected to it yet.
    Coming,
}

impl Cause {
    /// Every cause: a kit row asserts each has a text in every language.
    #[cfg(test)]
    pub(crate) const ALL: [Self; 3] = [Self::NeedsSelection, Self::NoRight, Self::Coming];

    /// The id of the shared text of this cause in the host files.
    pub(crate) const fn text_id(self) -> &'static str {
        match self {
            Self::NeedsSelection => "menu-disabled-needs-selection",
            Self::NoRight => "menu-disabled-no-right",
            Self::Coming => "host-menu-coming-why",
        }
    }
}

/// The cause of the grey state of `item`; `click` = `None` when the window can carry no click (then only the selection is known).
pub(crate) fn cause(click: Option<&Click>, item: &MenuItem) -> Cause {
    let chosen = click
        .filter(|_| item.needs_record)
        .and_then(|c| chosen_record(c, item));
    if item.needs_record && chosen.is_none() {
        return Cause::NeedsSelection;
    }
    match (click, item.command.as_deref()) {
        (Some(c), Some(command))
            if form_for(&*c.ctx.records, item.source, command, chosen.as_deref()).is_none() =>
        {
            Cause::NoRight
        }
        _ => Cause::Coming,
    }
}

/// The command's own text for its grey state: the id of its declared label plus `.grey`; `None` = the module says none.
fn own(click: &Click, item: &MenuItem) -> Option<String> {
    let command = item.command.as_deref()?;
    let label = click
        .ctx
        .records
        .command_decl(item.source, command)?
        .label?;
    let id = format!("{label}.grey");
    let said = click.ctx.say.say(&id);
    (said != id).then_some(said)
}

/// The sentence of the tooltip of a grey line: the command's own text, else the text of the cause.
pub(crate) fn reason(texts: &Mf2Texts, click: Option<&Click>, item: &MenuItem) -> String {
    click
        .and_then(|c| own(c, item))
        .unwrap_or_else(|| texts.plain(cause(click, item).text_id()))
}
