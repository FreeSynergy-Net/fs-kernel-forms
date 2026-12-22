//! Which component of `fs-components` draws a block: the shared views, and the one a page needs of its own.
//!
//! Pattern: Abstract Factory (widget of the contract in, view out).

use fs_components::blinc::core::owner::Owner;
use fs_components_core::form_read::FormInput;
use fs_components_core::form_view::{BlincFormView, BlincMounted, DrawCtx};
use fs_components_widgets::select;

use super::Ctx;
use crate::components::Components;

/// The view of the widget the catalog names for `block`, made by the package the registry holds for it.
fn view_of(components: &Components, block: &str) -> Option<Box<dyn BlincFormView>> {
    components.view_of(&crate::blocks::widget_of(block)?)
}

/// Whether a function draws the block: the one composition, or a component of the registry with a view.
pub(crate) fn has(components: &Components, name: &str) -> bool {
    super::compositions::of(name).is_some()
        || crate::blocks::widget_of(name).is_some_and(|widget| components.draws(&widget))
}

/// Why a block of the catalog is not drawn, in words for the list: its widget has no view, or the contract names none.
pub(crate) fn missing(name: &str) -> String {
    match crate::blocks::widget_of(name) {
        Some(w) => format!("widget {w} has no view"),
        None => "no widget in the contract".to_owned(),
    }
}

/// The view of the block for THIS page: the `select` is given the scope of the page (the package's view holds none), every other block
/// has the view its package makes.
pub(super) fn view_for(ctx: &Ctx, name: &str) -> Option<ViewFor> {
    let shared = view_of(&ctx.components, name)?;
    if shared.widget() == select::form_view::WIDGET {
        return Some(ViewFor(Box::new(select::form_view::View::with_scope(
            ctx.scope.clone(),
        ))));
    }
    Some(ViewFor(shared))
}

/// The view of one placement, made for it by the package of its widget.
pub(super) struct ViewFor(pub(super) Box<dyn BlincFormView>);

impl ViewFor {
    pub(super) fn mount(&self, input: FormInput, ctx: DrawCtx) -> Box<dyn BlincMounted> {
        Owner::detached(|| self.0.mount(input, ctx))
    }
}
