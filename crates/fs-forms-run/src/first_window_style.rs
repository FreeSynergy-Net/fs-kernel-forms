//! The styles of the host window of a first act: the sheet of the host and the one of the program joined ONCE, and the swap of the
//! theme when the program shows (the launch took the sheet of the form only, the program did not exist yet).
//!
//! Pattern: Adapter over the theme of fs-components (`bundle`, `ThemeState::init`), the same call `launch` makes.

use fs_components::blinc::theme::ThemeState;
use fs_components_app::{AppWidget, Element, Screen, Surface};
use fs_components_widgets::states;

/// A surface with nothing in it (to read the style sheet of the bare shell).
struct Nothing;

impl Surface for Nothing {
    fn build(&self, _: f32, _: f32) -> Box<dyn Element> {
        Box::new(fs_components::blinc::layout::div::div())
    }
}

/// What the host surface adds to the sheet of its shell once the program shows: the sheet of the program without the shell part the
/// host has, and the sheet of the form states, each once.
pub(crate) fn joined(program: &AppWidget) -> String {
    let blank = AppWidget::new(
        "",
        vec![Screen::new("blank", "blank", std::sync::Arc::new(Nothing))],
    )
    .map(|w| w.styles())
    .unwrap_or_default();
    let all = program.styles();
    let own = all.strip_prefix(&blank).unwrap_or(&all);
    if own.contains(states::STYLES) {
        own.to_owned()
    } else {
        format!("{own}{}", states::STYLES)
    }
}

/// The sheet of the form states alone (the host sheet at the launch).
pub(crate) fn form_only() -> String {
    states::STYLES.to_owned()
}

/// The theme of the running window takes the sheet `host` has now (with a window; without one nothing is swapped).
pub(crate) fn restyle(host: &AppWidget) {
    if let Some(theme) = ThemeState::try_get() {
        ThemeState::init(fs_components_render::bundle(&host.styles()), theme.scheme());
    }
}
