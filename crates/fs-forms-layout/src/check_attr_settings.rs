//! The attributes that are a setting reference (`set = { active = { setting = "program.tasks.start-view" } }`): only the `active` of a
//! frame takes one, and its key must have the form of a setting key. Whether the program declares the key is the host's to say when the
//! page opens; the program's catalog is not known here.
//!
//! Pattern: Template method (one walk over the place tree, appending codes; see `check_places`).

use crate::codes::LayoutCode;
use crate::doc::{Item, PageDoc};
use crate::ids::ElemId;
use crate::place::{AttrDoc, AttrValue, PlaceNode};
use fs_kernel_types::coded::Coded;

/// The one attribute of the one kind of node that may be a setting.
const ACTIVE: &str = "active";

fn one(a: &Item<AttrDoc>, allowed: bool, out: &mut Vec<Coded<LayoutCode>>) {
    let AttrValue::Setting(key) = &a.v.value else {
        return;
    };
    let cause = if !(allowed && a.v.name == ACTIVE) {
        "not-here"
    } else if !AttrValue::key_fits(key) {
        "key-invalid"
    } else {
        return;
    };
    out.push(
        Coded::new(LayoutCode::AttrSettingInvalid)
            .with_text(
                "elem",
                a.elem.as_ref().map_or("", ElemId::as_str).to_string(),
            )
            .with_text("name", a.v.name.clone())
            .with_text("cause", cause.to_string()),
    );
}

fn go(items: &[Item<PlaceNode>], out: &mut Vec<Coded<LayoutCode>>) {
    for i in items {
        match &i.v {
            PlaceNode::Block(b) => b.set.iter().for_each(|a| one(a, false, out)),
            PlaceNode::Frame(f) => {
                f.set.iter().for_each(|a| one(a, true, out));
                go(&f.children, out);
            }
            _ => {}
        }
    }
}

/// The problems of the setting references of the tree of one page.
pub(crate) fn check(page: &PageDoc, out: &mut Vec<Coded<LayoutCode>>) {
    go(&page.places, out);
}
