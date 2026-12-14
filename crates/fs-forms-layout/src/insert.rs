//! Inserting ONE new element into a description: a menu entry or an action, next to an anchor. Pure: no store, no catalog; the
//! result is checked by the caller like every other result of an op.
//!
//! Pattern: Strategy (kind of the new element, `NewBody`) with the position rules in one place; the closed set of the two kinds
//! the fills need is told apart HERE only (a third kind is a new variant and one arm in `insert_into`).

use crate::doc::{ActionDoc, Item, LayoutDoc, MenuDoc};
use crate::elems::find;
use crate::ids::{ElemId, ElemKind, ElemRef};
use crate::overlay::{Cause, Position};

/// The fields of the element an `insert` op brings. The op's `kind` must be the kind of the body.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NewBody {
    /// A menu entry (a child of an existing menu line, or beside it).
    Menu(MenuDoc),
    /// An action.
    Action(ActionDoc),
}

impl NewBody {
    /// The element kind this body is for.
    #[must_use]
    pub fn kind(&self) -> ElemKind {
        match self {
            Self::Menu(_) => ElemKind::Menu,
            Self::Action(_) => ElemKind::Action,
        }
    }

    /// Puts the element at `position` of `anchor`. Refused (the description stays as it was): the op's kind is not the body's
    /// (`type-mismatch`), the id is taken (`result-invalid`), no such anchor of this kind (`anchor-removed`), an action as
    /// first or last child (`field-unknown`: an action has no children).
    pub(crate) fn insert_into(
        self,
        doc: &mut LayoutDoc,
        kind: ElemKind,
        new_elem: &ElemId,
        (anchor, position): (&ElemId, Position),
    ) -> Result<(), Cause> {
        if kind != self.kind() {
            return Err(Cause::TypeMismatch);
        }
        let new_ref = ElemRef {
            kind,
            elem: new_elem.clone(),
        };
        if find(doc, &new_ref).is_some() {
            return Err(Cause::ResultInvalid);
        }
        match self {
            Self::Menu(m) => {
                let mut new = Some(item(new_elem, m));
                if place_menu(&mut doc.menu, &mut new, anchor, position) {
                    Ok(())
                } else {
                    Err(Cause::AnchorRemoved)
                }
            }
            Self::Action(a) => place_flat(&mut doc.actions, item(new_elem, a), anchor, position),
        }
    }
}

fn item<T>(elem: &ElemId, v: T) -> Item<T> {
    Item {
        elem: Some(elem.clone()),
        line: 0,
        v,
    }
}

/// Index for a sibling position; `None` for the child positions.
fn sibling_at(i: usize, position: Position) -> Option<usize> {
    match position {
        Position::Before => Some(i),
        Position::After => Some(i + 1),
        Position::FirstChild | Position::LastChild => None,
    }
}

fn place_flat<T>(
    list: &mut Vec<Item<T>>,
    new: Item<T>,
    anchor: &ElemId,
    position: Position,
) -> Result<(), Cause> {
    let i = list
        .iter()
        .position(|x| x.elem.as_ref() == Some(anchor))
        .ok_or(Cause::AnchorRemoved)?;
    list.insert(sibling_at(i, position).ok_or(Cause::FieldUnknown)?, new);
    Ok(())
}

/// Walks the menu tree; `new` is taken out when the anchor is found (`false` = it is not in the tree).
fn place_menu(
    items: &mut Vec<Item<MenuDoc>>,
    new: &mut Option<Item<MenuDoc>>,
    anchor: &ElemId,
    position: Position,
) -> bool {
    let Some(i) = items.iter().position(|x| x.elem.as_ref() == Some(anchor)) else {
        return items
            .iter_mut()
            .any(|m| place_menu(&mut m.v.children, new, anchor, position));
    };
    let Some(entry) = new.take() else {
        return false;
    };
    match (sibling_at(i, position), position) {
        (Some(at), _) => items.insert(at, entry),
        (None, Position::FirstChild) => items[i].v.children.insert(0, entry),
        (None, _) => items[i].v.children.push(entry),
    }
    true
}
