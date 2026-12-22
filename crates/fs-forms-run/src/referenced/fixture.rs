//! An offer of the catalog as a detail page is given it: one record whose field `package` refers to a `Package`.
//!
//! Pattern: none (test fixture).

use fs_components_core::form_read::FormRow;
use fs_forms_bind::{Basic, FormRef, ModuleForm};
use fs_kernel_types::describe::{FieldDescription, TypeDescription};
use fs_kernel_types::types_capnp::BasicType;

use crate::form_data::{FormData, FormRecords};

/// The records holding the one offer.
pub(crate) fn offer_records() -> FormRecords {
    FormRecords {
        forms: vec![offer()],
        ..FormRecords::default()
    }
}

/// An offer: one record whose field `package` refers to a `Package`.
fn offer() -> FormData {
    let form = ModuleForm {
        form: FormRef {
            name: "single-record".into(),
            major: 1,
            minor: 2,
        },
        data_type: String::new(),
        map: vec![
            ("label".into(), vec!["name".into()]),
            ("fields".into(), vec!["package".into()]),
        ],
        fields: vec![
            ("name".into(), Basic::Text),
            ("package".into(), Basic::Reference),
        ],
    };
    let mut row = FormRow::of(
        "entry:ref/maps",
        &[("label", "Maps"), ("fields", "fs-maps")],
    );
    for (channel, values) in &mut row.values {
        if channel == "fields" {
            for v in values {
                "package".clone_into(&mut v.path);
            }
        }
    }
    let mut description = TypeDescription::new("Offer", "fs-catalog", "", "offer");
    description.fields =
        vec![FieldDescription::new("package", BasicType::Reference).target("Package")];
    FormData::read_only(form, vec![row]).with_type_description(description)
}
