//! The declared form of a fixed source passes the form check of the host (`fs_forms_bind::match_form`, the same rules as the starter's
//! `form_check::misfit`): every mapped channel has a field of the module whose basic type the channel takes. Run over the output of every
//! fixed source that serves a catalog form.
//!
//! Limit: the catalog is converted to bind's `FormDef` here (a copy of `fs-forms-run`'s `forms()`, which is crate-private); no component is
//! given, so only the red rules of the channels are checked (unmapped, count, basic), not the version or the block.

use fs_forms_bind::{Basic, Channel, Count, FormDef, Grundtyp, Kind, Matched, match_form};
use fs_forms_testdata::{Anchor, Period, SampleBuilder, SampleSpec, SetWish};
use fs_kernel_interfaces::forms::{Art, catalog};
use fs_kernel_types::Zone;

fn grundtyp(art: Art) -> Grundtyp {
    match art {
        Art::Records => Grundtyp::Records,
        Art::Flag => Grundtyp::Flag,
        Art::Command => Grundtyp::Command,
        Art::Time => Grundtyp::Time,
        Art::Reference => Grundtyp::Reference,
        Art::Number => Grundtyp::Number,
        _ => Grundtyp::Text,
    }
}

fn basic(word: &str) -> Basic {
    match word {
        "Text" => Basic::Text,
        "Email" => Basic::Email,
        "Phone" => Basic::Phone,
        "Number" => Basic::Number,
        "Bool" => Basic::Bool,
        "Date" => Basic::Date,
        "DateTime" => Basic::DateTime,
        "Choice" => Basic::Choice,
        "Reference" => Basic::Reference,
        "Keywords" => Basic::Keywords,
        "Link" => Basic::Link,
        "Image" => Basic::Image,
        _ => Basic::Unknown,
    }
}

fn forms() -> Vec<FormDef> {
    catalog()
        .iter()
        .map(|f| FormDef {
            name: f.name.clone(),
            major: u32::try_from(f.version.major).unwrap(),
            minor: u32::try_from(f.version.minor).unwrap(),
            channels: f
                .channels
                .iter()
                .map(|c| Channel {
                    name: c.name.clone(),
                    kinds: c
                        .arts
                        .iter()
                        .map(|a| Kind {
                            grundtyp: grundtyp(*a),
                            basics: a.allowed_basics().iter().map(|w| basic(w)).collect(),
                        })
                        .collect(),
                    required: c.required,
                    count: Count {
                        min: c.count.min,
                        max: c.count.max,
                    },
                })
                .collect(),
        })
        .collect()
}

/// The codes the host check says red for the declaration of `source` served as `form`.
fn red(form: &str, data_type: &str, source: &str) -> Vec<String> {
    let set = SampleBuilder::new(SampleSpec {
        seed: 1,
        anchor: Anchor {
            period: Period::Month(2026, 11),
            zone: Zone::iana("Europe/Berlin").unwrap(),
        },
        sets: vec![SetWish::new(form, data_type, 0).fixed(source)],
        forbid: Vec::new(),
    })
    .build()
    .expect("builds");
    match match_form(&forms(), &set.declared[0], &[], None) {
        Matched::Refused(codes) => codes.iter().map(|c| format!("{c:?}")).collect(),
        _ => Vec::new(),
    }
}

#[test]
fn capture_sample_fits_the_form_check() {
    assert_eq!(
        red("tiles@^1.1.0", "Capture", "capture.sample"),
        Vec::<String>::new()
    );
}

#[test]
fn table_books_fits_the_form_check() {
    assert_eq!(
        red("rows@^1.0.0", "Record", "table.books"),
        Vec::<String>::new()
    );
}

#[test]
fn settings_sample_fits_the_form_check() {
    assert_eq!(
        red("rows@^1.0.0", "Setting", "settings.sample"),
        Vec::<String>::new()
    );
}

#[test]
fn groups_sample_fits_the_form_check() {
    assert_eq!(
        red("rows@^1.0.0", "Group", "groups.sample"),
        Vec::<String>::new()
    );
}

#[test]
fn files_sample_fits_the_form_check() {
    assert_eq!(
        red("rows@^1.0.0", "Entry", "files.sample"),
        Vec::<String>::new()
    );
}

#[test]
fn look_sample_fits_the_form_check() {
    assert_eq!(
        red("rows@^1.0.0", "Setting", "look.sample"),
        Vec::<String>::new()
    );
}

#[test]
fn sound_sample_fits_the_form_check() {
    assert_eq!(
        red("rows@^1.0.0", "Setting", "sound.sample"),
        Vec::<String>::new()
    );
}

#[test]
fn packages_sample_fits_the_form_check() {
    assert_eq!(
        red("rows@^1.0.0", "Package", "packages.sample"),
        Vec::<String>::new()
    );
}

#[test]
fn permit_sample_fits_the_form_check() {
    assert_eq!(
        red("rows@^1.0.0", "Setting", "permit.sample"),
        Vec::<String>::new()
    );
}

#[test]
fn groups_sample_single_record_fits_the_form_check() {
    assert_eq!(
        red("single-record@^1.2.0", "Group", "groups.sample"),
        Vec::<String>::new()
    );
}
