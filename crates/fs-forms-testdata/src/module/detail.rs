//! The page of the form that shows ONE record, taken from the list the record is in (define once: the list holds the record).
//!
//! Pattern: Projection – the single-record answer is a view of the same `Rec` a list table holds (same id, same revision, same values),
//! reduced to what the detail form declares; no second invention of the record. Departure: only when the detail table has no record of
//! that id itself (a fixed source of the detail form, e.g. the people directory, keeps serving its own).

use crate::project::{self, Rec, Table, Values};

/// The id without the `urn:uuid:` of an IRI.
pub(super) fn bare(id: &str) -> &str {
    id.strip_prefix("urn:uuid:").unwrap_or(id)
}

/// What of a list value the detail table shows: the channel of the detail form that the list reads the path from (a channel of ONE field, e.g.
/// the label: the list calls it `name`, the detail `label`), else the path itself when the detail declares it as a field.
fn path_in(detail: &Table, list: &Table, path: &str) -> Option<String> {
    let channels = project::data_channels(&detail.form);
    let channel = list
        .map
        .iter()
        .find(|(c, f)| c == path || (f.len() == 1 && f[0] == path))
        .map(|(c, _)| c.as_str());
    if let Some(c) = channel.filter(|c| channels.contains(c)) {
        return Some(c.to_owned());
    }
    let declared = detail.map.iter().any(|(_, f)| f.iter().any(|f| f == path));
    (declared || channels.contains(&path)).then(|| path.to_owned())
}

/// The record `scope` names as the detail table `at` shows it: the record of another table of the same data type (a list) with that id,
/// reduced to what the detail form declares. `None` when no other table has such a living record.
pub(super) fn of_list(tables: &[Table], at: usize, scope: &str) -> Option<Rec> {
    if scope.is_empty() {
        return None;
    }
    let detail = &tables[at];
    tables
        .iter()
        .enumerate()
        .filter(|(i, t)| *i != at && t.kind == detail.kind)
        .find_map(|(_, t)| {
            let r = t
                .recs
                .iter()
                .find(|r| r.alive && bare(&r.id) == bare(scope))?;
            let values: Values = r
                .values
                .iter()
                .filter_map(|(path, texts)| Some((path_in(detail, t, path)?, texts.clone())))
                .collect();
            Some(Rec {
                id: r.id.clone(),
                rev: r.rev,
                values,
                alive: true,
            })
        })
}
