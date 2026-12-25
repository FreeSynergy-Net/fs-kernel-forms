//! Tests: every code this crate itself emits has its own sentence in English and German, so no path draws a bare code. The codes are
//! read from the sources (the first word of `Coded::new`, `refused`, `WriteRefused::new` ..., the `host-*`/`ref-*` constants and the
//! codes of [`crate::error::HostError`]), so a new code without a sentence is red here.
//!
//! Pattern: none (tests).

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use crate::words::TEXTS;

/// What a code is written after.
const CONSTRUCTORS: [&str; 6] = [
    "Coded::new(",
    "WriteRefused::new(",
    "WriteRefused::at_field(",
    "refused(",
    "refused_field(",
    "Coded::new(\n",
];
/// A literal that starts like this is a code wherever it stands.
const PREFIXES: [&str; 3] = ["\"host-notice-", "\"host-error-", "\"ref-"];
/// Not shown to anybody: the probe of the test data, and the reason a source field stays free text.
const NOT_SHOWN: [&str; 4] = [
    "probe-no-layout",
    "probe-no-set",
    "probe-no-source",
    "scope",
];

fn sources(dir: &Path, out: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(dir).expect("src").flatten() {
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().into_owned();
        if name.contains("test") || name.contains("fixture") || name == "kit" || name == "kit.rs" {
            continue;
        }
        if path.is_dir() {
            sources(&path, out);
        } else if path.extension().is_some_and(|e| e == "rs") {
            out.push(path);
        }
    }
}

fn is_code(word: &str) -> bool {
    word.contains('-') && !word.ends_with('-') && crate::refusal_id::is_code(word)
        || word == "unsupported"
}

/// The literal that starts at `text` (after its opening quote).
fn literal(text: &str) -> &str {
    text.split('"').next().unwrap_or("")
}

fn codes() -> BTreeSet<String> {
    let mut files = Vec::new();
    sources(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("src"),
        &mut files,
    );
    let mut out = BTreeSet::new();
    for file in files {
        // a Windows checkout has CRLF line ends
        let text = std::fs::read_to_string(file)
            .expect("a source")
            .replace("\r\n", "\n");
        let text = text.split("#[cfg(test)]\nmod").next().unwrap_or("");
        for start in CONSTRUCTORS {
            for rest in text.split(start).skip(1) {
                if let Some(word) = rest.trim_start().strip_prefix('"') {
                    out.insert(literal(word).to_owned());
                }
            }
        }
        for start in PREFIXES {
            for rest in text.split(start).skip(1) {
                out.insert(format!("{}{}", &start[1..], literal(rest)));
            }
        }
    }
    out.retain(|c| is_code(c) && !NOT_SHOWN.contains(&c.as_str()));
    // the codes of the errors of the host are written as `host-error-<code>`
    for code in [
        "no-socket",
        "layouts-unreachable",
        "layouts-contract-missing",
        "layout-missing",
        "description-missing",
        "layout-unreadable",
        "layout-store",
        "layout-ambiguous",
        "frontend-unknown",
        "frontend-ambiguous",
    ] {
        out.remove(code);
        out.insert(format!("host-error-{code}"));
    }
    // codes inside the problems of an unreadable description, not shown alone
    out.retain(|c| !c.starts_with("layout-"));
    out
}

/// The message ids of the host's file of `language` (a message with a variable has no text without its value, so the file is asked).
fn ids(language: &str) -> BTreeSet<&'static str> {
    TEXTS
        .iter()
        .filter(|s| s.language == language)
        .flat_map(|s| s.text.lines())
        .filter_map(|line| line.split_once(" =").map(|(id, _)| id))
        .collect()
}

#[test]
fn every_code_the_host_emits_has_a_sentence_in_english_and_german() {
    let codes = codes();
    assert!(codes.len() > 40, "the scan found {}", codes.len());
    for language in ["en", "de"] {
        let said = ids(language);
        let unsaid: Vec<&String> = codes
            .iter()
            .filter(|code| {
                !said.contains(code.as_str())
                    && !said.contains(format!("host-reason-{code}").as_str())
            })
            .collect();
        assert!(unsaid.is_empty(), "{language}: no sentence for {unsaid:?}");
    }
}
