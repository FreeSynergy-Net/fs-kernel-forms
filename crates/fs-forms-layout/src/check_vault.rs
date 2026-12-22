//! V8: a description never NAMES a word only the vault door may say (`introduce`, `lease`, `show-once`). The list and the one matcher live in
//! `fs-interfaces` (`VAULT_REFUSED_WORDS`, `WordMatcher::refuses`); this file only decides WHAT of a description is a name and asks the
//! matcher about it, so it never compares a string itself (whole words only: `lease-time` and `leasing` pass).
//!
//! Walked (the names a description gives to things that act or are acted on): the command word of every menu line (children too) and of
//! every `[[action]]` command, the workflow an action starts, the commands of `[form-by-kind]` rows, the data type of a source, the key of
//! a page, the name of a block, the slot of a binding, the names of the `set` attributes of blocks and frames (frames of the place tree too),
//! the names of views and of their orders, the key of a message. NOT walked: the text of a message, labels shown to the person (free
//! words may say "lease" in a sentence), and values of attributes.
//!
//! Pattern: Specification (one pure rule set, one question to the matcher [`WordMatcher`], a Strategy); only appends problems.

use fs_kernel_interfaces::vault::{VaultWords, WordMatcher};

use crate::codes::LayoutCode;
use crate::doc::{ActionTarget, Item, LayoutDoc, MenuDoc};
use crate::ids::ElemId;
use crate::place::{AttrDoc, PlaceNode};
use fs_kernel_types::BasicValue;
use fs_kernel_types::coded::Coded;

type Problems = Vec<Coded<LayoutCode>>;

/// Asks the matcher about names and collects the refusals.
struct Names<'a> {
    matcher: &'a dyn WordMatcher,
    out: &'a mut Problems,
}

impl Names<'_> {
    /// One written name at one element (`elem` empty when the item has none).
    fn name(&mut self, elem: Option<&ElemId>, written: &str) {
        if let Some(word) = self.matcher.refuses(written) {
            self.out.push(
                Coded::new(LayoutCode::VaultWordForbidden)
                    .with_text("elem", elem.map_or("", ElemId::as_str).to_string())
                    .with_text("word", word.as_str().to_string()),
            );
        }
    }

    fn attrs(&mut self, set: &[Item<AttrDoc>]) {
        for a in set {
            self.name(a.elem.as_ref(), &a.v.name);
        }
    }

    fn menu(&mut self, list: &[Item<MenuDoc>]) {
        for m in list {
            if let Some((_, command)) = &m.v.command {
                self.name(m.elem.as_ref(), command);
            }
            self.menu(&m.v.children);
        }
    }

    fn places(&mut self, list: &[Item<PlaceNode>]) {
        for n in list {
            if let PlaceNode::Frame(f) = &n.v {
                self.attrs(&f.set);
                self.places(&f.children);
            }
        }
    }
}

/// Runs the rule over a description; only appends problems.
pub(crate) fn check_vault_words(doc: &LayoutDoc, out: &mut Problems) {
    let matcher = VaultWords::standard();
    let mut n = Names {
        matcher: &matcher,
        out,
    };
    n.menu(&doc.menu);
    for s in &doc.sources {
        n.name(s.elem.as_ref(), &s.v.data_type);
    }
    for a in &doc.actions {
        match &a.v.target {
            ActionTarget::Command { command, .. } => n.name(a.elem.as_ref(), command),
            ActionTarget::Workflow(w) => n.name(a.elem.as_ref(), &w.canonical()),
            ActionTarget::Open { .. } => {}
        }
    }
    for row in &doc.form_by_kind {
        n.name(None, &row.command);
    }
    for p in &doc.pages {
        n.name(p.elem.as_ref(), &p.v.page);
        for b in p.v.leaves() {
            n.name(b.elem.as_ref(), &b.v.block);
            n.attrs(&b.v.set);
            for bd in &b.v.bindings {
                n.name(bd.elem.as_ref(), &bd.v.slot);
            }
        }
        n.places(&p.v.places);
    }
    for v in &doc.views {
        n.name(v.elem.as_ref(), &v.v.view);
        for o in &v.v.orders {
            n.name(o.elem.as_ref(), &o.v.name);
        }
    }
    for m in &doc.messages {
        n.name(m.elem.as_ref(), &m.v.key);
    }
}
