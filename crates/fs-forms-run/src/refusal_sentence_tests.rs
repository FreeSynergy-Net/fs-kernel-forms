//! Tests: what a dialog of the create question is told when the module says no.
//!
//! Pattern: none (tests).

use fs_components_core::form_write::WriteRefused;
use fs_components_words::Locale;

use crate::module_words::{SayChain, SayWith};
use crate::write_gate::ask_refused_said;

#[test]
fn a_refused_create_names_no_bare_code_in_either_language() {
    for lang in ["en", "de"] {
        let locale = Locale::from_posix(lang).expect("a locale");
        let chain = SayChain::new(std::collections::HashMap::new(), None).backed_by(&locale);
        for code in ["form-source-rejected", "some-module-code"] {
            let said = ask_refused_said(&WriteRefused::new(code), &chain).reason;
            assert!(said != code && said.len() > code.len(), "{lang}: {said}");
            // a ready sentence is not asked as a code a second time
            assert_eq!(chain.say(&said), said);
        }
    }
}
