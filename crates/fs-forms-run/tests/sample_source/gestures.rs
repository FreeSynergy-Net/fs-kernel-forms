//! The gestures of the board tests on the records of the sample module (move, quick-add), as the host gives them to the module.
//!
//! Pattern: Command (a gesture is an invocation of a channel of the form), over the `Records` port.

use fs_forms_run::FormAt;

use fs_forms_run::Records;
use fs_kernel_decision::RequestAnswer;

use super::{FORM, card, other_column};

fn pair(name: &str, value: &str) -> (String, String) {
    (name.to_owned(), value.to_owned())
}

/// The card `key` dropped into column `to` (the gesture on the channel `move`).
pub fn move_card(records: &dyn Records, key: &str, to: &str) -> RequestAnswer {
    records.invoke(
        FormAt::unsaid(FORM),
        "move",
        Some(key),
        &[pair("column", to)],
    )
}

/// A card titled `title` quick-added to `column` (the gesture on the channel `create`).
pub fn add_card(records: &dyn Records, column: &str, title: &str) -> RequestAnswer {
    records.invoke(
        FormAt::unsaid(FORM),
        "create",
        None,
        &[pair("column", column), pair("title", title)],
    )
}

/// The `n`-th card of a fresh board dropped into a column it is not in (the same cards on every fresh board).
pub fn move_nth(records: &dyn Records, n: usize) -> RequestAnswer {
    let key = card(n);
    move_card(records, &key, &other_column(&key))
}
