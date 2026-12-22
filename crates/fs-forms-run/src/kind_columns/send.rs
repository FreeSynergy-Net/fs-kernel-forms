//! The call of a command on the records of a kind: the kind named, empty inputs left out, a setter as one call per changed column.
//!
//! Pattern: Command expansion (one change dialog, several calls of the module, each on the revision the one before left).

use fs_kernel_decision::{RequestAnswer, Ruling};
use fs_kernel_interfaces::module::RevisionToken;

use super::KindColumns;
use super::shape::{KIND, Shape, VALUE_PREFIX};
use crate::form_at::FormAt;

impl KindColumns {
    /// The call(s) of `command`: a setter is one call per changed column, each on the revision the one before left; other shapes
    /// leave out empty inputs and name the kind.
    pub(super) fn send(
        &self,
        at: FormAt<'_>,
        command: &str,
        record: Option<&str>,
        args: &[(String, String)],
        expect: Option<&RevisionToken>,
    ) -> (RequestAnswer, Option<String>) {
        let shape = self.shape_of(at.source, command);
        let Some((_, kind)) = self.kind_of(at.source).filter(|_| shape.is_some()) else {
            return self.call(at, command, record, args, expect);
        };
        self.pages.forget();
        let kind = (KIND.to_owned(), kind.to_owned());
        if shape != Some(Shape::Setter) {
            let mut sent: Vec<_> = args.to_vec();
            sent.retain(|(name, value)| !(value.is_empty() && name.contains('.')));
            sent.push(kind);
            return self.call(at, command, record, &sent, expect);
        }
        let record_id = record.unwrap_or_default();
        let mut last = (crate::accepted(), None);
        let mut seen = expect.cloned();
        for (name, text) in args.iter().filter(|(n, _)| n.starts_with(VALUE_PREFIX)) {
            let column = &name[VALUE_PREFIX.len()..];
            if self
                .current(at.source, record_id, column)
                .as_deref()
                .unwrap_or_default()
                == text
            {
                continue;
            }
            let one = [
                kind.clone(),
                ("field".to_owned(), column.to_owned()),
                ("value".to_owned(), text.clone()),
            ];
            last = self.call(at, command, record, &one, seen.as_ref());
            if !matches!(last.0, Ruling::Yes(_)) {
                break;
            }
            seen = self.inner.revision(at, record_id);
        }
        last
    }

    /// One call to the inner records: with the revision the reader saw when there is one.
    fn call(
        &self,
        at: FormAt<'_>,
        command: &str,
        record: Option<&str>,
        args: &[(String, String)],
        expect: Option<&RevisionToken>,
    ) -> (RequestAnswer, Option<String>) {
        match expect {
            Some(_) => self
                .inner
                .invoke_command_expecting(at, command, record, args, expect),
            None => self.inner.invoke_command_made(at, command, record, args),
        }
    }
}
