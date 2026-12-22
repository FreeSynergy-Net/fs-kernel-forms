//! The components a host draws with: the registry the host hands in, kept behind one small handle.
//!
//! The registry decides which component draws a widget; this host never names a kind of component. Where the registry comes from is
//! the composition root's choice ([`Components::standard`] is the root of a host that links every component of its build; a host with
//! another set builds its own registry and calls [`Components::new`]). Nothing here is global: every window keeps the handle it was given.
//!
//! Pattern: Registry handle (Null Object when empty) – a cheap clone of the registry the host owns, asked by the widget of the catalog.

use std::fmt;
use std::sync::Arc;

use fs_components_core::components::{
    ComponentPackage, ComponentRegistry, PackageAssets, StyleSheet, WidgetName,
};
use fs_components_core::form_view::BlincFormView;
use fs_kernel_types::CheckedName;

/// The registry of components of one host, shared by everything it draws.
#[derive(Clone)]
pub struct Components(Arc<ComponentRegistry>);

impl Components {
    /// The handle over the registry the host composed.
    #[must_use]
    pub fn new(registry: ComponentRegistry) -> Self {
        Self(Arc::new(registry))
    }

    /// No component at all: nothing is drawn, and every block says it has no view (Null Object).
    #[must_use]
    pub fn none() -> Self {
        Self::new(ComponentRegistry::default())
    }

    /// The components this build links (`fs_components::standard()`): the composition root of a host that draws with all of them.
    #[must_use]
    pub fn standard() -> Self {
        Self::new(fs_components::standard())
    }

    /// The package that draws `widget`; `None` = no component brings one.
    fn package_of(&self, widget: &str) -> Option<&Arc<dyn ComponentPackage>> {
        self.0.package_of(&WidgetName::parse(widget).ok()?)
    }

    /// Whether a component draws `widget`.
    #[must_use]
    pub(crate) fn draws(&self, widget: &str) -> bool {
        self.package_of(widget).is_some()
    }

    /// A view of the component of `widget`, made fresh for the asker.
    #[must_use]
    pub(crate) fn view_of(&self, widget: &str) -> Option<Box<dyn BlincFormView>> {
        self.package_of(widget).map(|p| p.view())
    }

    /// The style sheets of the components of `widgets`, each once (what the packages ship; a widget with none adds nothing).
    pub(crate) fn sheets_of(&self, widgets: &[WidgetName]) -> Vec<&StyleSheet> {
        self.0.sheets_of(widgets)
    }

    /// Every widget with a component.
    pub(crate) fn widgets(&self) -> Vec<WidgetName> {
        self.0.widgets().cloned().collect()
    }

    /// The registry itself, for the words its packages ask for.
    pub(crate) fn registry(&self) -> &ComponentRegistry {
        &self.0
    }
}

impl Default for Components {
    fn default() -> Self {
        Self::none()
    }
}

impl fmt::Debug for Components {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Components({})", self.0.len())
    }
}

impl PartialEq for Components {
    fn eq(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.0, &other.0)
    }
}

impl Eq for Components {}
