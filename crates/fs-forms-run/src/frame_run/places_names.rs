//! `from = "places"` (the default of the contract): one name per child at `tab`, taken from the child itself (its `name`, its title as
//! the label). The choice lives in memory of the mounted frame only; nothing is stored, no word of it leaves the frame.
//!
//! Pattern: Strategy (one object of [`super::names_from::NamesFrom`]) with its mounted half [`LivePlaces`], Adapter over the children
//! of the page that are parts already.

use std::sync::{Arc, Mutex, PoisonError};

use fs_components_core::named_children::{Named, NamedChildren};
use fs_components_widgets::named_children::Keyed;
use fs_forms_layout::{FrameDoc, PlaceNode};

use super::FramePart;
use super::names_from::{LiveNames, NamesFrom, TAB};
use crate::draw::Ctx;
use crate::parts::Part;
use crate::view::Coded;

/// The code of the lock for a child at `tab` that has no name.
pub(super) const UNNAMED: &str = "frame-places-unnamed";

/// `from = "places"`.
pub(super) struct Places;

impl Keyed for Places {
    fn key(&self) -> &'static str {
        "places"
    }
}

/// The name of a node of the description, if it has a usable one.
fn name_of(node: &PlaceNode) -> Option<&str> {
    match node {
        PlaceNode::Block(b) => b.name.as_deref(),
        PlaceNode::Frame(f) => f.name.as_deref(),
        _ => None,
    }
    .filter(|n| !n.is_empty())
}

impl NamesFrom for Places {
    fn locks(&self, frame: &FrameDoc) -> Vec<Coded> {
        let unnamed = frame
            .children
            .iter()
            .filter(|c| c.v.place() == TAB)
            .any(|c| name_of(&c.v).is_none());
        if unnamed {
            vec![Coded::new(UNNAMED)]
        } else {
            Vec::new()
        }
    }

    fn mount(&self, frame: &FramePart<'_>, _ctx: &Ctx) -> Option<Box<dyn LiveNames>> {
        Some(Box::new(LivePlaces(Arc::new(PlaceNames::of_parts(
            frame.children,
        )))))
    }
}

/// The name and the words of a child part at `tab`.
fn part_name(part: &Part) -> Option<(&str, Option<&str>)> {
    match part {
        Part::Block {
            place, name, title, ..
        }
        | Part::Frame {
            place, name, title, ..
        } if place == TAB => name.as_deref().map(|n| (n, title.as_deref())),
        _ => None,
    }
}

/// The names of the children at `tab`, in the order of the description; the label is the title, the name where there is none.
fn named(children: &[Part]) -> Vec<Named> {
    children
        .iter()
        .filter_map(part_name)
        .map(|(name, title)| Named::new(name, title.unwrap_or(name)))
        .collect()
}

/// The names and the one choice of a frame of places.
#[derive(Debug)]
pub(super) struct PlaceNames {
    state: Mutex<(Vec<Named>, Option<String>)>,
}

impl PlaceNames {
    /// The names of the children at `tab`; the first one is chosen.
    pub(super) fn of_parts(children: &[Part]) -> Self {
        Self::new(named(children))
    }

    /// The first child is chosen.
    fn new(names: Vec<Named>) -> Self {
        let first = names.first().map(|n| n.key.clone());
        Self {
            state: Mutex::new((names, first)),
        }
    }

    /// Other names (a language that changed): the choice stays when its child is still there, else the first child.
    fn replace(&self, names: Vec<Named>) {
        let mut s = self.state.lock().unwrap_or_else(PoisonError::into_inner);
        if s.0 == names {
            return;
        }
        let kept = s.1.clone().filter(|k| names.iter().any(|n| &n.key == k));
        s.1 = kept.or_else(|| names.first().map(|n| n.key.clone()));
        s.0 = names;
    }
}

impl NamedChildren for PlaceNames {
    fn names(&self) -> Vec<Named> {
        self.state
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .0
            .clone()
    }

    fn chosen(&self) -> Option<String> {
        self.state
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .1
            .clone()
    }

    fn choose(&self, key: Option<&str>) {
        let mut s = self.state.lock().unwrap_or_else(PoisonError::into_inner);
        match key {
            None => s.1 = None,
            Some(k) if s.0.iter().any(|n| n.key == k && !n.disabled) => s.1 = Some(k.to_owned()),
            Some(_) => {}
        }
    }
}

struct LivePlaces(Arc<PlaceNames>);

impl LiveNames for LivePlaces {
    fn set(&self) -> Arc<dyn NamedChildren> {
        self.0.clone()
    }

    fn refresh(&self, frame: &FramePart<'_>, _ctx: &Ctx) {
        self.0.replace(named(frame.children));
    }

    fn child_of<'a>(&self, key: &str, children: &'a [Part]) -> Option<&'a Part> {
        children
            .iter()
            .find(|p| part_name(p).is_some_and(|(name, _)| name == key))
    }

    fn nameless<'a>(&self, _children: &'a [Part]) -> Option<&'a Part> {
        None
    }
}
