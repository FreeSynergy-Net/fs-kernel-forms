//! The source number of a grouping counts from 1: 0 and the number after the last source are refused, 1 and the last pass; the
//! refusal names the number in the parameter `source` (the word the text of `layout-error-source-unknown` uses), not `index`.
//!
//! Pattern: none (tests).
mod support;

use fs_forms_layout::*;
use fs_kernel_types::coded::Coded;
use support::*;

/// A board with two sources and one grouping binding that names source `n`.
fn check_source(n: u32) -> Result<Layout, Vec<Coded<LayoutCode>>> {
    let mut d = doc("board");
    for i in 1..=2 {
        d.sources.push(item(
            &format!("source:{i}"),
            SourceDoc {
                range: "tasks@>=0.2, <0.3".into(),
                data_type: "Task".into(),
                scope: None,
            },
        ));
    }
    let b = &mut d.pages[0].v.blocks[0].v.bindings[0].v;
    b.from = BindFrom::Grouping("assignee".into());
    b.source = Some(n);
    d.check(&OpenCatalog, &Limits::declared())
}

fn unknown(r: Result<Layout, Vec<Coded<LayoutCode>>>) -> Vec<String> {
    r.err()
        .unwrap_or_default()
        .iter()
        .filter(|c| c.param_text("cause") == Some("bind-source-unknown"))
        .map(|c| c.param_text("source").unwrap_or("-").to_owned())
        .collect()
}

#[test]
fn the_edges_of_the_source_numbers() {
    assert_eq!(unknown(check_source(0)), ["0"], "0 is no source");
    assert!(unknown(check_source(1)).is_empty(), "the first source");
    assert!(unknown(check_source(2)).is_empty(), "the last source");
    assert_eq!(unknown(check_source(3)), ["3"], "one past the last");
}
