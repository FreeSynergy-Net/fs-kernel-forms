//! What the rows of a form say about one record.
//!
//! Pattern: Value Object (queries on the read).

use fs_kernel_interfaces::module::RevisionToken;

use super::FormData;

impl FormData {
    /// The values of the module field `field` on the record `record`, never another field's; `None` = these data cannot say (the field
    /// is not mapped or the record is not here), an empty list = they say it has no value.
    pub(super) fn value_of(&self, record: &str, field: &str) -> Option<Vec<String>> {
        // the rows are by channel: the channel the module maps `field` to
        let (channel, _) = self
            .declared
            .map
            .iter()
            .find(|(_, fields)| fields.iter().any(|f| f == field))?;
        let row = self.rows.iter().find(|r| r.key == record)?;
        let values = row.field(channel, field).into_iter();
        Some(
            values
                .filter(|v| !v.is_empty())
                .map(str::to_owned)
                .collect(),
        )
    }

    /// The revision this read says the record `record` had (`None` = it says none, or the record is not here).
    pub(super) fn revision_of(&self, record: &str) -> Option<RevisionToken> {
        self.revisions
            .iter()
            .find(|(key, _)| key == record)
            .map(|(_, token)| token.clone())
    }
}
