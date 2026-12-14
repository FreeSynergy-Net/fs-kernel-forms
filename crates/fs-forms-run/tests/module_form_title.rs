//! The title of a first-act form (finding 1 of run 6): the text the serving module brings for the command, else the shared "Set up";
//! never the raw id. The explaining sentence is a hook: absent = none.

mod module_form_common;

use std::sync::Arc;

use fs_components_words::Locale;
use fs_forms_run::{FirstAct, Records, TITLE_FALLBACK, words};
use module_form_common::{Calls, Heard, me, me_create_real, module, request};

#[test]
fn the_title_is_never_the_raw_command_id() {
    let writer = Arc::new(Calls::default());
    let records: Arc<dyn Records> = module(me(), me_create_real(), Vec::new(), &writer);
    let heard = Arc::new(Heard::default());
    let seq = FirstAct::new(records, request(me().form, &heard)).begin();
    let session = seq.session().expect("the form starts");
    let (texts, en) = (words(&Locale::english()), Locale::english());
    // these records bring no words: the title is the shared text, not the label key of the command
    let title = session.title_text(&texts, &en);
    assert_eq!(title, texts.plain(TITLE_FALLBACK));
    assert_ne!(title, session.page().title);
    assert_eq!(session.explaining_text(&texts, &en), None);
}
