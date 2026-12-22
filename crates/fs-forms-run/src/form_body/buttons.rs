//! The page of a form without fields: the title, its lines (rows, refusal) and Confirm and Cancel on the empty state.
//!
//! Pattern: Strategy (one [`FormBody`]); Command objects for the two buttons.

use std::sync::Arc;

use fs_components_app::Element;
use fs_components_widgets::states::EmptyState;

use super::{BodyParts, FormBody};

/// The body of a page with two buttons.
pub(super) struct Buttons {
    parts: Arc<BodyParts>,
}

impl Buttons {
    pub(super) fn new(parts: BodyParts) -> Self {
        Self {
            parts: Arc::new(parts),
        }
    }
}

/// The person pressed Confirm: accepted, the window is done; refused, the page shows the code.
fn confirm(parts: &BodyParts) {
    match parts.session.confirm_gesture() {
        Ok(()) => (parts.hooks.done)(),
        Err(_) => (parts.hooks.wake)(),
    }
}

impl FormBody for Buttons {
    fn build(&self, _height: f32) -> Box<dyn Element> {
        let parts = &self.parts;
        let lines = parts.session.lines(&parts.texts(), &parts.locale());
        let title = parts.session.title_text(&parts.texts(), &parts.locale());
        let mut state = EmptyState::new(&title).id("module-form");
        if !lines.is_empty() {
            state = state.text(&lines.join("\n"));
        }
        let [yes, no] = parts
            .session
            .page()
            .buttons()
            .map(|b| parts.texts().plain(b.word()));
        let (on_yes, on_no) = (Arc::clone(parts), Arc::clone(parts));
        // like the dialog of `create_ask`, the confirm runs `gate.fire` in the click itself (no longer block of the UI than that one)
        Box::new(
            state
                .named_action("confirm", &yes, None, move || confirm(&on_yes))
                .named_action("cancel", &no, None, move || (on_no.hooks.done)())
                .build(),
        )
    }

    #[cfg(feature = "testing")]
    fn press_confirm(&self) {
        confirm(&self.parts);
    }
}
