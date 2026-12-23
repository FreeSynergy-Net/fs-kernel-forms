//! Pattern: none (tests of the sentence of a code).

use fs_components_words::Locale;

use super::*;
use crate::words::words;

#[test]
fn a_missing_or_old_module_is_said_in_plain_words_with_its_name_in_both_languages() {
    for lang in ["en", "de"] {
        let texts = words(&Locale::from_posix(lang).expect("a locale"));
        for code in [
            "host-notice-module-not-installed",
            "host-notice-module-too-old",
            "host-notice-source-module-not-declared",
        ] {
            let notice = Coded::new(code)
                .with("contract", "person")
                .with("package", "fs-module-person");
            let said = line(&texts, &notice);
            assert!(said.contains("person"), "{lang}: {said}");
            assert!(!said.contains("host-notice"), "{lang}: {said}");
            assert!(
                !said.contains("contract=") && !said.contains("{$"),
                "{lang}: {said}"
            );
        }
    }
}
