//! What a page keeps over a rebuild: the mounted components of its blocks and its frames.
//!
//! Pattern: Repository (per page, in memory).

use std::sync::{Arc, LockResult, Mutex, MutexGuard, PoisonError};

use fs_components_widgets::splitter::Splitter;

use super::Slot;
use crate::frame_run::{FramePart, MountedFrame, run_of};
use crate::place_info::PlaceInfo;

/// One kept frame: its element id and settings, and the mounted object.
type KeptFrame = (String, PlaceInfo, Arc<dyn MountedFrame>);

/// The mounted things of one page.
#[derive(Default)]
pub(crate) struct Mounts {
    blocks: Mutex<Vec<Slot>>,
    frames: Mutex<Vec<KeptFrame>>,
    /// Where the divider of the `workbench` strip stands: kept over a rebuild, for the session (nothing in settings).
    strip: Mutex<Option<Splitter>>,
}

impl Mounts {
    /// The components of the blocks.
    pub(crate) fn lock(&self) -> LockResult<MutexGuard<'_, Vec<Slot>>> {
        self.blocks.lock()
    }

    /// The divider of the strip: the kept one, else a new one at `share` percent (any share from 0 to 100; the drawn divider takes
    /// the limits of the window it is drawn in).
    pub(crate) fn strip(&self, name: &str, share: f64) -> Splitter {
        self.strip
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .get_or_insert_with(|| Splitter::new(name, share, 0.0, 100.0, 1.0))
            .clone()
    }

    /// The kept frame of `(element, settings)`, else a new one of the frame `name`.
    pub(crate) fn frame(
        &self,
        name: &str,
        part: &FramePart<'_>,
        ctx: &super::Ctx,
    ) -> Option<Arc<dyn MountedFrame>> {
        let kept = self
            .frames
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .iter()
            .find(|k| k.0 == part.elem && k.1 == *part.info)
            .map(|k| k.2.clone());
        if kept.is_some() {
            return kept;
        }
        // mounted outside the lock: mounting may choose, and the listeners of a choice run at once
        let mounted = run_of(name).mount(part, ctx)?;
        let mut frames = self.frames.lock().unwrap_or_else(PoisonError::into_inner);
        frames.retain(|k| k.0 != part.elem);
        frames.push((part.elem.to_owned(), part.info.clone(), mounted.clone()));
        Some(mounted)
    }
}

#[cfg(test)]
pub(crate) mod tabs_tests;
