//! The parts of a screen with their sentences made before drawing (`Part`), and the notice of a locked part. A locked part is one
//! `partial-notice` listing every code with its sentence; no widget is painted by hand.
//!
//! Pattern: Interpreter (the nodes of the composition in, the parts out); the sentences are made here so the surfaces only draw.

use crate::form_at::SourceId;
use crate::view::PlaceText;
use fs_forms_layout::AttrValue;
use std::fmt::Write as _;

use fs_components_mf2::Mf2Texts;
use fs_components_widgets::states::{self, PartialNotice};
use fs_components_words::{Args, TextId, Words};

use crate::compose::Node;
use crate::panel::{Embedded, Panels};
use crate::place_info::PlaceInfo;
use crate::view::Coded;

/// A part, with its sentences already made.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Part {
    /// A block that is built; the host has a drawing for the state blocks only.
    Block {
        place: String,
        elem: String,
        block: String,
        /// The name among the siblings of a frame that names its children.
        name: Option<String>,
        source: SourceId,
        title: Option<String>,
        text: Option<PlaceText>,
        info: PlaceInfo,
    },
    /// A frame this host runs, with the parts of its places.
    Frame {
        place: String,
        elem: String,
        frame: String,
        /// The name among the siblings of a frame that names its children, and the words of the title.
        name: Option<String>,
        title: Option<String>,
        /// The `active` attribute: which child is open at the start (a name, or the key of a setting).
        active: Option<AttrValue>,
        info: PlaceInfo,
        children: Vec<Part>,
    },
    /// Not drawn: the name of the part and one line per code.
    Locked { name: String, lines: Vec<String> },
    /// An empty page with its sentence.
    Empty(String),
    /// A frontend of another (or the same) program, opened as a panel in this place: its own page, drawn here.
    Panel {
        place: String,
        head: String,
        child: Embedded,
    },
}

impl Part {
    /// The placement (the name of a locked part; `""` for an empty page).
    pub(crate) fn place(&self) -> &str {
        match self {
            Self::Block { place, .. } | Self::Frame { place, .. } | Self::Panel { place, .. } => {
                place
            }
            Self::Locked { name, .. } => name,
            Self::Empty(_) => "",
        }
    }

    /// This part and everything inside it, a frame before its children.
    pub(crate) fn walk(&self) -> Vec<&Part> {
        let mut out = vec![self];
        if let Self::Frame { children, .. } = self {
            out.extend(children.iter().flat_map(Part::walk));
        }
        out
    }
}

/// The sentence of a code. A sentence that names parameters of the code is written for a reader and stands alone (it says nothing without
/// them); any other one has the code and its parameters behind it, and a code without a sentence is told by `host-notice-unknown`.
pub(crate) fn line(texts: &Mf2Texts, c: &Coded) -> String {
    let said = texts.plain(&c.code);
    if said == c.code {
        let args = c
            .params
            .iter()
            .fold(Args::new(), |a, (k, v)| a.text(k, v.as_str()));
        let filled = texts.say(&TextId::new(c.code.as_str()), &args);
        if filled.text() != c.code {
            return filled.text().to_owned();
        }
    }
    // a code nobody has a sentence for is never shown bare
    let mut out = if said.is_empty() || said == c.code {
        let args = Args::new().text("code", c.code.as_str());
        texts
            .say(&TextId::new("host-notice-unknown"), &args)
            .text()
            .to_owned()
    } else {
        format!("{said} ({})", c.code)
    };
    for (k, v) in &c.params {
        let _ = write!(out, " {k}={v}");
    }
    out
}

pub(crate) fn parts(texts: &Mf2Texts, nodes: &[Node]) -> Vec<Part> {
    parts_with(texts, nodes, &Panels::new())
}

/// The parts of `nodes`; a frontend node is the panel the owner opened for its place (`panels`), a locked part when there is none (this
/// window has no owner, or the child was refused). A node in a window of its own draws nothing here.
pub(crate) fn parts_with(texts: &Mf2Texts, nodes: &[Node], panels: &Panels) -> Vec<Part> {
    nodes
        .iter()
        .filter_map(|n| {
            Some(match n {
                Node::Frontend { embed, .. } if !embed.panel => return None,
                Node::Frontend { place, embed } => match panels.get(place) {
                    Some(Ok((head, child))) => Part::Panel {
                        place: place.clone(),
                        head: head.clone(),
                        child: child.clone(),
                    },
                    other => {
                        let why = match other {
                            Some(Err(c)) => c.clone(),
                            _ => Coded::new("host-notice-frontend-not-opened")
                                .with("frontend", embed.key.frontend.clone()),
                        };
                        Part::Locked {
                            name: place.clone(),
                            lines: vec![line(texts, &why)],
                        }
                    }
                },
                Node::Block {
                    place,
                    elem,
                    block,
                    name,
                    title,
                    text,
                    info,
                    source,
                    ..
                } => Part::Block {
                    name: name.clone(),
                    place: place.clone(),
                    elem: elem.clone(),
                    block: block.clone(),
                    source: *source,
                    title: title.clone(),
                    text: text.clone(),
                    info: info.clone(),
                },
                Node::Frame {
                    place,
                    elem,
                    frame,
                    name,
                    title,
                    active,
                    info,
                    children,
                } => Part::Frame {
                    active: active.clone(),
                    name: name.clone(),
                    title: title.clone(),
                    place: place.clone(),
                    elem: elem.clone(),
                    frame: frame.clone(),
                    info: info.clone(),
                    children: parts_with(texts, children, panels),
                },
                Node::Locked { place, codes } => Part::Locked {
                    name: place.clone().unwrap_or_default(),
                    lines: codes.iter().map(|c| line(texts, c)).collect(),
                },
                Node::Empty { .. } => Part::Empty(texts.plain("host-page-empty")),
            })
        })
        .collect()
}

/// The lines of a notice, the name of the part in front of the first one, and how many parts the notice counts (one per line).
pub(crate) fn notice_items(name: &str, lines: &[String]) -> (Vec<String>, usize) {
    let mut missing = lines.to_vec();
    if let (false, Some(first)) = (name.is_empty(), missing.first_mut()) {
        *first = format!("{name}: {first}");
    }
    let total = missing.len();
    (missing, total)
}

/// The notice of a locked part: the component `partial-notice` with the lines and the count (its lead says "N of M").
pub(crate) fn notice(labels: &states::Labels, name: &str, lines: &[String]) -> PartialNotice {
    let (missing, total) = notice_items(name, lines);
    PartialNotice::new(labels, &missing, total)
}

#[cfg(test)]
mod line_tests;
#[cfg(test)]
mod tests;
