//! The words of a choice field, as sentences: a description says `[[message]] key = "enum-<type>-<field>-<word>"` (the title-case word)
//! and `key = "enum-<type>-<field>-<word>-meaning"` (one line for a tooltip or detail) for each choice word of a field of the type
//! the module describes (`<type>` in lower case, `<field>` as the module names it, `<word>` as the module lists it in `choices`, hyphens
//! included). The host asks the forms which type, field and word the key means and hands the sentence to the components under
//! `enum.<type>.<field>.<word>` (`.meaning` for the line). A word without a sentence is not handed out: the component shows the raw
//! word, never an empty cell. A key that names no choice of any field is said by [`unresolved`], never silently dropped.
//!
//! Pattern: Adapter (the flat message keys in, the dotted keys the components ask out; the forms are the dictionary of the split).

use crate::form_data::FormData;

/// What a head key starts with while it still waits for its split (`head_words::of` makes it from `enum-<rest>`).
const WAITING: &str = "enum.";

/// The key the components ask for the flat `rest` (`package-state-not-ours-meaning`), `None` when no field of `forms` has that choice.
fn asked(rest: &str, forms: &[FormData]) -> Option<String> {
    forms.iter().find_map(|form| {
        let description = form.type_description.as_ref()?;
        let kind = description.name.to_lowercase();
        description.fields.iter().find_map(|field| {
            field.choices.iter().find_map(|word| {
                let flat = format!("{kind}-{}-{word}", field.name);
                let tail = rest.strip_prefix(&flat)?;
                let dotted = format!("{WAITING}{kind}.{}.{word}", field.name);
                match tail {
                    "" => Some(dotted),
                    "-meaning" => Some(format!("{dotted}.meaning")),
                    _ => None,
                }
            })
        })
    })
}

/// `heads` with each waiting key split by the choices of `forms`; a key that names no choice is left out (said by [`unresolved`]). With
/// no forms (records not connected) nothing can be split, the heads stay as they are.
pub(crate) fn resolve(heads: &[(String, String)], forms: &[FormData]) -> Vec<(String, String)> {
    heads
        .iter()
        .filter_map(|(key, sentence)| match key.strip_prefix(WAITING) {
            Some(rest) if !forms.is_empty() => asked(rest, forms).map(|k| (k, sentence.clone())),
            _ => Some((key.clone(), sentence.clone())),
        })
        .collect()
}

/// The waiting keys that name no choice of any field of `forms` (a slip such as `enum-package-state-instaled`). Nothing without forms.
pub(crate) fn unresolved(heads: &[(String, String)], forms: &[FormData]) -> Vec<String> {
    if forms.is_empty() {
        return Vec::new();
    }
    heads
        .iter()
        .filter_map(|(key, _)| key.strip_prefix(WAITING).map(|rest| (key, rest)))
        .filter(|(_, rest)| asked(rest, forms).is_none())
        .map(|(key, _)| key.clone())
        .collect()
}

#[cfg(test)]
mod tests;
