//! A command the description binds to the record a `detail-page` shows, as a button of the page: an `[[action]]` with the trigger
//! `button` is, for a detail page, the same gesture as the trigger `menu` (the line of the menu of the record), so the page draws it in
//! its pinned action row and a press goes the one way every menu line goes (`FireRow::run_entry`: the question first, then the gesture).
//! The action names its place (`at`), or none: then it is for every detail page that reads the same source as the action does. The
//! description needs no new word; a menu action of the place already draws a button.
//!
//! Pattern: Adapter (the `button` actions of the description in, the `menu` actions of the detail pages out), applied only where the
//! page has no menu action for the command yet.

use fs_components_widgets::detail_page::form_view::WIDGET;
use fs_forms_layout::Layout;

use crate::view::ActionView;

/// The trigger a button of a detail page is.
const BUTTON: &str = "button";
/// The trigger of the line of the menu of a record.
const MENU: &str = "menu";

/// The `menu` actions the `button` actions make for the detail pages of `layout`, that `existing` does not have yet.
pub(crate) fn from_buttons(layout: &Layout, existing: &[ActionView]) -> Vec<ActionView> {
    let doc = layout.doc();
    let places: Vec<(String, crate::form_at::SourceId)> = doc
        .pages
        .iter()
        .flat_map(|p| crate::drawn_places::blocks(&p.v))
        .filter(|(_, b)| crate::blocks::widget_of(&b.block).as_deref() == Some(WIDGET))
        .filter_map(|(elem, b)| {
            elem.map(|e| {
                (
                    e.as_str().to_owned(),
                    crate::form_at::SourceId::from_layout(doc.source_of(b)),
                )
            })
        })
        .collect();
    let mut out: Vec<ActionView> = Vec::new();
    for button in existing
        .iter()
        .filter(|a| a.trigger == BUTTON && a.open.is_none())
    {
        for (place, source) in &places {
            let named = button.at.as_deref();
            if named.is_some_and(|at| at != place) || (named.is_none() && button.source != *source)
            {
                continue;
            }
            let taken = existing.iter().chain(&out).any(|a| {
                a.trigger == MENU
                    && a.command == button.command
                    && a.at.as_deref() == Some(place.as_str())
            });
            if !taken {
                let mut menu = button.clone();
                MENU.clone_into(&mut menu.trigger);
                menu.at = Some(place.clone());
                out.push(menu);
            }
        }
    }
    out
}
