//! A page with one `tabs` frame over two children (`board`, `list`) made by hand, for the tests of the places names and of the start
//! child: the real frame mounted by the real registry, what it draws seen by the names of the children it asks for.
//!
//! Pattern: none (test harness).

use std::sync::{Arc, Mutex, PoisonError};

use fs_components::blinc::layout::div::div;

use crate::SourceId;
use crate::draw::Ctx;
use crate::draw::mounts::tabs_tests::toolkit;
use crate::draw::place_tests::ctx as tests_ctx;
use crate::frame_run::{DrawChild, FramePart, MountedFrame};
use crate::parts::Part;
use crate::place_info::PlaceInfo;
use fs_forms_layout::AttrValue;

const ELEM: &str = "frame:board/views";

pub(crate) fn child(name: &str, title: Option<&str>) -> Part {
    Part::Block {
        name: Some(name.to_owned()),
        place: "tab".to_owned(),
        elem: format!("block:board/views/{name}"),
        block: "board".to_owned(),
        source: SourceId::UNSAID,
        title: title.map(str::to_owned),
        text: None,
        info: PlaceInfo::default(),
    }
}

/// A frame of two places with its mount.
pub(crate) struct Views {
    pub(crate) ctx: Ctx,
    pub(crate) info: PlaceInfo,
    pub(crate) children: Vec<Part>,
    /// The `active` attribute of the frame.
    pub(crate) active: Option<AttrValue>,
}

impl Views {
    pub(crate) fn new() -> Self {
        toolkit();
        fs_components::blinc::theme::ThemeState::init_default();
        Self {
            ctx: tests_ctx(),
            info: PlaceInfo::default(),
            active: None,
            children: vec![child("board", Some("Board")), child("list", Some("List"))],
        }
    }

    pub(crate) fn part(&self) -> FramePart<'_> {
        FramePart {
            elem: ELEM,
            active: self.active.as_ref(),
            info: &self.info,
            children: &self.children,
        }
    }

    pub(crate) fn mounted(&self) -> Arc<dyn MountedFrame> {
        self.ctx
            .mounts
            .frame("tabs", &self.part(), &self.ctx)
            .expect("the frame is mounted")
    }

    /// Draws the frame; the names of the children it drew.
    pub(crate) fn draw(&self) -> Vec<String> {
        let drawn = Arc::new(Mutex::new(Vec::new()));
        let seen = drawn.clone();
        let child: DrawChild = Arc::new(move |part, _, _| {
            if let Part::Block { name, .. } = part {
                seen.lock()
                    .unwrap_or_else(PoisonError::into_inner)
                    .push(name.clone().unwrap_or_default());
            }
            div()
        });
        let _ = self
            .mounted()
            .draw(&self.part(), &self.ctx, (800.0, 600.0), &child);
        let drawn = drawn.lock().unwrap_or_else(PoisonError::into_inner);
        drawn.clone()
    }
}
