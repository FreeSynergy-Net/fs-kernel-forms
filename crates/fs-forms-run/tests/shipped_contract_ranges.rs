//! The shipped forms name the contracts they read with a full `major.minor.patch` range.
//!
//! Pattern: Specification - a shipped description is valid only if every `contract = "name@>=A.B.C, <D.E.F"` carries three-part
//! versions; the host refuses a two-part range and shows a red bar in every window (found 23.12.2026 in `S-F1-liste.toml`).

use std::fs;
use std::path::{Path, PathBuf};

fn toml_files(dir: &Path, into: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(dir).expect("forms dir") {
        let path = entry.expect("entry").path();
        if path.is_dir() {
            toml_files(&path, into);
        } else if path.extension().is_some_and(|e| e == "toml") {
            into.push(path);
        }
    }
}

fn three_parts(version: &str) -> bool {
    let parts: Vec<&str> = version.trim().split('.').collect();
    parts.len() == 3
        && parts
            .iter()
            .all(|p| !p.is_empty() && p.chars().all(|c| c.is_ascii_digit()))
}

/// The range of a `contract = "name@range"` line, if the line is one.
fn range_of(line: &str) -> Option<&str> {
    let rest = line
        .trim()
        .strip_prefix("contract")?
        .trim_start()
        .strip_prefix('=')?
        .trim();
    let quoted = rest.strip_prefix('"')?.split('"').next()?;
    quoted.split_once('@').map(|(_, range)| range)
}

#[test]
fn every_shipped_contract_range_has_three_part_versions() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../forms");
    let mut files = Vec::new();
    toml_files(&root, &mut files);
    assert!(
        !files.is_empty(),
        "no shipped description found under {}",
        root.display()
    );
    let mut bad = Vec::new();
    for file in &files {
        let text = fs::read_to_string(file).expect("read");
        for (n, line) in text.lines().enumerate() {
            let Some(range) = range_of(line) else {
                continue;
            };
            let ok = range.split(',').all(|bound| {
                let v = bound.trim().trim_start_matches(|c| {
                    c == '>' || c == '<' || c == '=' || c == '^' || c == '~'
                });
                three_parts(v)
            });
            if !ok {
                bad.push(format!("{}:{}: {}", file.display(), n + 1, line.trim()));
            }
        }
    }
    assert!(
        bad.is_empty(),
        "two-part contract ranges:\n{}",
        bad.join("\n")
    );
}

#[test]
fn a_two_part_range_is_caught() {
    assert_eq!(
        range_of(r#"contract = "settings@>=0.1, <0.2""#),
        Some(">=0.1, <0.2")
    );
    assert!(!three_parts("0.1"));
    assert!(three_parts("0.1.0"));
}
