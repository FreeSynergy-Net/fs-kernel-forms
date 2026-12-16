//! Which component of `fs-components` draws a block: the shared views, and the one a page needs of its own.
//!
//! Pattern: Abstract Factory (widget of the contract in, view out).

use std::sync::OnceLock;

use fs_components::blinc::core::owner::Owner;
#[allow(deprecated)] // `views()`: replaced by the registry in card R2b (CHECKLIST)
use fs_components::views;
use fs_components_core::form_read::FormInput;
use fs_components_core::form_view::{BlincFormView, BlincMounted, DrawCtx};
use fs_components_widgets::select;

use super::Ctx;

#[allow(deprecated)] // `views()`: replaced by the registry in card R2b (CHECKLIST)
/// The views of `fs-components`, made once.
pub(super) fn all_views() -> &'static [Box<dyn BlincFormView>] {
    static VIEWS: OnceLock<Vec<Box<dyn BlincFormView>>> = OnceLock::new();
    VIEWS.get_or_init(views)
}

/// The view of the widget the catalog names for `block`.
fn view_of(block: &str) -> Option<&'static dyn BlincFormView> {
    let widget = crate::blocks::widget_of(block)?;
    all_views()
        .iter()
        .find(|v| v.widget() == widget)
        .map(|v| &**v)
}

/// Whether a function draws the block: the one composition, or a component with a view.
pub(crate) fn has(name: &str) -> bool {
    name == "sidebar" || view_of(name).is_some()
}

/// Why a block of the catalog is not drawn, in words for the list: its widget has no view, or the contract names none.
pub(crate) fn missing(name: &str) -> String {
    match crate::blocks::widget_of(name) {
        Some(w) => format!("widget {w} has no view"),
        None => "no widget in the contract".to_owned(),
    }
}

/// The view of the block for THIS page: the `select` is given the scope of the page (the shared views hold none), every other block
/// has the one shared view.
pub(super) fn view_for(ctx: &Ctx, name: &str) -> Option<ViewFor> {
    let shared = view_of(name)?;
    if shared.widget() == select::form_view::WIDGET {
        return Some(ViewFor::Own(Box::new(select::form_view::View::with_scope(
            ctx.scope.clone(),
        ))));
    }
    Some(ViewFor::Shared(shared))
}

/// A view of this page or the shared one.
pub(super) enum ViewFor {
    Own(Box<dyn BlincFormView>),
    Shared(&'static dyn BlincFormView),
}

impl ViewFor {
    pub(super) fn mount(&self, input: FormInput, ctx: DrawCtx) -> Box<dyn BlincMounted> {
        Owner::detached(|| match self {
            Self::Own(v) => v.mount(input, ctx),
            Self::Shared(v) => v.mount(input, ctx),
        })
    }
}
