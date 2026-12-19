//! A template command is asked column by column and sent with the kind of the source.
//!
//! Pattern: none (tests).

use std::sync::{Arc, Mutex};

use super::*;
use crate::WireRow;
use crate::command_params::param;

type Sent = Arc<Mutex<Vec<(String, String)>>>;

/// Records of a module with the kind "Books" and one template command.
struct Table(Sent);

fn books() -> FormData {
    let form = fs_forms_bind::ModuleForm {
        data_type: "Record".to_owned(),
        form: fs_forms_bind::FormRef {
            name: "rows".to_owned(),
            major: 1,
            minor: 0,
        },
        map: Vec::new(),
        fields: Vec::new(),
    };
    FormData::read_only(form, Vec::new())
}

impl Records for Table {
    fn side(&self) -> Vec<SideItem> {
        Vec::new()
    }
    fn forms(&self) -> Arc<Vec<FormData>> {
        Arc::new(vec![books()])
    }
    fn command_params(&self, _: SourceId, _: &str) -> Vec<Param> {
        vec![param("kind", true), param("value.<field>", false)]
    }
    fn wire_page(&self, _: FormAt<'_>, scope: &str) -> Result<Option<Vec<WireRow>>, Coded> {
        assert_eq!(scope, "kinds");
        let values = [
            ("label", "Books"),
            ("field.title", "text"),
            ("field.pages", "integer"),
        ];
        Ok(Some(vec![WireRow {
            id: "Books".to_owned(),
            values: values.map(|(p, t)| (p.to_owned(), t.to_owned())).to_vec(),
        }]))
    }
    fn invoke_command(
        &self,
        _: FormAt<'_>,
        _: &str,
        _: Option<&str>,
        args: &[(String, String)],
    ) -> RequestAnswer {
        *self.0.lock().unwrap() = args.to_vec();
        crate::accepted()
    }
}

fn pair(a: &str, b: &str) -> (String, String) {
    (a.to_owned(), b.to_owned())
}

#[test]
fn one_input_per_column_and_the_kind_is_the_scope_of_the_source() {
    let sent = Sent::default();
    let records = KindColumns::of(Arc::new(Table(sent.clone())), vec![(1, "Books".to_owned())]);
    let source = SourceId::from_layout(1);
    let asked = records.command_params(source, "table.record.add");
    let names: Vec<&str> = asked.iter().map(|p| p.name.as_str()).collect();
    assert_eq!(names, ["value.title", "value.pages"]);
    assert_eq!(asked[0].label.as_deref(), Some("field.title"));

    let typed = [pair("value.title", "Emma"), pair("value.pages", "")];
    let at = FormAt::new(source, "rows@1.0.0");
    let _ = records.invoke_command(at, "table.record.add", None, &typed);
    assert_eq!(
        *sent.lock().unwrap(),
        [pair("value.title", "Emma"), pair("kind", "Books")]
    );
}

#[test]
fn a_source_without_a_kind_keeps_the_command_as_declared() {
    let records = KindColumns::of(
        Arc::new(Table(Sent::default())),
        vec![(1, "Films".to_owned())],
    );
    let asked = records.command_params(SourceId::from_layout(1), "table.record.add");
    assert_eq!(asked.len(), 2);
}

#[test]
fn a_scope_that_is_no_kind_of_the_module_leaves_every_command_as_it_is() {
    let sent = Sent::default();
    let records = KindColumns::of(Arc::new(Table(sent.clone())), vec![(1, "rows".to_owned())]);
    let source = SourceId::from_layout(1);
    let names = |p: Vec<Param>| p.into_iter().map(|p| p.name).collect::<Vec<_>>();
    assert_eq!(
        names(records.command_params(source, "picture.update")),
        ["kind", "value.<field>"]
    );
    let typed = [pair("kind", "frame"), pair("value.x", "")];
    let at = FormAt::new(source, "rows@1.0.0");
    let _ = records.invoke_command(at, "picture.update", None, &typed);
    assert_eq!(*sent.lock().unwrap(), typed);
}
