//! The source reference of a binding (format 4): only `grouping` may name a source, and the source must exist.
//!
//! Pattern: Template method (like `check.rs`): a small function that only appends problems.

use crate::codes::LayoutCode;
use crate::doc::{BindFrom, BindingDoc, Item};
use crate::ids::ElemId;
use fs_kernel_types::coded::Coded;

/// `binding-invalid` with `cause = bind-source-kind{kind}` when a binding other than `grouping` names a source, and
/// `bind-source-unknown{source}` when the number is not one of the `sources` sources (numbers count from 1).
pub(crate) fn check_binding_sources(
    list: &[Item<BindingDoc>],
    sources: usize,
    out: &mut Vec<Coded<LayoutCode>>,
) {
    for b in list {
        let Some(n) = b.v.source else { continue };
        let elem = b.elem.as_ref().map_or("", ElemId::as_str);
        let bad = |cause: &str| {
            Coded::new(LayoutCode::BindingInvalid)
                .with_text("elem", elem.to_string())
                .with_text("cause", cause.to_string())
        };
        if !matches!(b.v.from, BindFrom::Grouping(_)) {
            out.push(bad("bind-source-kind").with_text("kind", b.v.from.word().to_string()));
        } else if n == 0 || usize::try_from(n).map_or(true, |n| n > sources) {
            out.push(bad("bind-source-unknown").with_text("source", n.to_string()));
        }
    }
}
