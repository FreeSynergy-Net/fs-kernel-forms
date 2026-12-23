//! Narrow mirrors of the values bind reads from the catalog (accepts), the type catalog and the records service.
//!
//! Pattern: Anti-corruption mirror; each kind object parses and says its own word (`Basic::from_word`, `Basic::word`). Replaced by the real types when `forms_f1_v1` is set (edge noted in the report).

/// How a field is used in a block.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Role {
    /// Editable.
    Input,
    /// Read-only, full.
    Display,
    /// Short form (card).
    Compact,
    /// Chip (filter values).
    Chip,
}

/// Basic type of a field.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Basic {
    /// Text.
    Text,
    /// E-mail address.
    Email,
    /// Phone number.
    Phone,
    /// Number.
    Number,
    /// Yes / no.
    Bool,
    /// Date.
    Date,
    /// Date and time.
    DateTime,
    /// One of a list.
    Choice,
    /// Reference to another record (`target`).
    Reference,
    /// Keywords.
    Keywords,
    /// Link (needs a scheme list per use).
    Link,
    /// Image (needs a scheme list per use).
    Image,
    /// Text of several lines (`multilineText` of the sheet).
    MultilineText,
    /// Whole number from 0 up (`whole` of the sheet).
    Whole,
    /// Span of time (`duration` of the sheet).
    Duration,
    /// Number with a unit, `<decimal> <unit canonical>` (`measure` of the sheet; the declared dimension is not carried yet, see CHECKLIST.md).
    Measure,
    /// A basic this version does not know.
    Unknown,
}

impl Role {
    /// The schema name (code parameter), never a `Debug` text.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Role::Input => "input",
            Role::Display => "display",
            Role::Compact => "compact",
            Role::Chip => "chip",
        }
    }
}

impl Basic {
    /// Every basic this version knows, in the order of the enum (`Unknown` is no word and is not in the list).
    pub const ALL: [Basic; 16] = [
        Basic::Text,
        Basic::Email,
        Basic::Phone,
        Basic::Number,
        Basic::Bool,
        Basic::Date,
        Basic::DateTime,
        Basic::Choice,
        Basic::Reference,
        Basic::Keywords,
        Basic::Link,
        Basic::Image,
        Basic::MultilineText,
        Basic::Whole,
        Basic::Duration,
        Basic::Measure,
    ];

    /// The word the form catalog (`Art::allowed_basics` of `fs-interfaces`) uses for this basic: the ONE place that says it.
    /// `Unknown` has none.
    #[must_use]
    pub const fn word(self) -> Option<&'static str> {
        match self {
            Basic::Text => Some("Text"),
            Basic::Email => Some("Email"),
            Basic::Phone => Some("Phone"),
            Basic::Number => Some("Number"),
            Basic::Bool => Some("Bool"),
            Basic::Date => Some("Date"),
            Basic::DateTime => Some("DateTime"),
            Basic::Choice => Some("Choice"),
            Basic::Reference => Some("Reference"),
            Basic::Keywords => Some("Keywords"),
            Basic::Link => Some("Link"),
            Basic::Image => Some("Image"),
            Basic::MultilineText => Some("MultilineText"),
            Basic::Whole => Some("Whole"),
            Basic::Duration => Some("Duration"),
            Basic::Measure => Some("Measure"),
            Basic::Unknown => None,
        }
    }

    /// The basic a catalog word names (parse once, here); a word this version does not know is [`Basic::Unknown`], one rule for every
    /// unknown word (a field of that type would fit; the equality test against the real table keeps it out).
    #[must_use]
    pub fn from_word(word: &str) -> Basic {
        Basic::ALL
            .into_iter()
            .find(|b| b.word() == Some(word))
            .unwrap_or(Basic::Unknown)
    }

    /// The schema name (code parameter), never a `Debug` text.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Basic::Text => "text",
            Basic::Email => "email",
            Basic::Phone => "phone",
            Basic::Number => "number",
            Basic::Bool => "bool",
            Basic::Date => "date",
            Basic::DateTime => "date-time",
            Basic::Choice => "choice",
            Basic::Reference => "reference",
            Basic::Keywords => "keywords",
            Basic::Link => "link",
            Basic::Image => "image",
            Basic::MultilineText => "multilineText",
            Basic::Whole => "whole",
            Basic::Duration => "duration",
            Basic::Measure => "measure",
            Basic::Unknown => "unknown",
        }
    }

    /// Basics that carry a per-use list of allowed address schemes.
    #[must_use]
    pub fn has_schemes(self) -> bool {
        matches!(self, Basic::Link | Basic::Image)
    }
}

/// A field as described by the type catalog.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FieldDesc {
    /// Field path.
    pub path: Vec<String>,
    /// Basic type.
    pub basic: Basic,
    /// For references: the target type.
    pub target: Option<String>,
    /// Never editable.
    pub read_only: bool,
}

/// A command as described by the type catalog.
#[derive(Clone, Debug, PartialEq, Eq)]
// Four independent facts of one command in the type catalog (a mirror of F1); a state machine would hide them.
#[allow(clippy::struct_excessive_bools)]
pub struct CommandDesc {
    /// `false`: shown as "coming".
    pub supported: bool,
    /// Changes data.
    pub writes: bool,
    /// Acts on one record (needs a selection).
    pub on_record: bool,
    /// Type-level right (c0 86): the command name is in `Shape.may` (the list; a missing entry means NO right). A type command
    /// such as `create` without this right is hidden, even when it is "coming"; there is no "shown, the provider answers forbidden".
    pub type_may: bool,
}

/// Why a field is hidden for this person.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HiddenReason {
    /// No right.
    NoRight,
    /// Sensitive.
    Sensitive,
}

/// One record as the records service shows it to the asking person.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RecordView {
    /// Record id.
    pub id: String,
    /// Commands this person may run on it.
    pub may: Vec<String>,
    /// Hidden fields (dotted path, reason).
    pub hidden: Vec<(String, HiddenReason)>,
    /// Values by dotted path.
    pub values: Vec<(String, String)>,
}

/// A page of records.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RecordPage {
    /// The records.
    pub records: Vec<RecordView>,
    /// Exact total.
    pub total: Option<u64>,
    /// Estimated total.
    pub total_estimated: Option<u64>,
}

/// Limits a page must keep.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Limits {
    /// Largest allowed value in bytes (the limit itself is allowed).
    pub value_max: usize,
}

impl Default for Limits {
    fn default() -> Self {
        Self { value_max: 65_536 }
    }
}

/// Search kind of a query.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SearchKind {
    /// Prefix search.
    #[default]
    Prefix,
    /// Whole words.
    Words,
}

/// The rule "a scheme basic needs its complete per-use list". Mirror of F1b's `schemes_rule` (the one rule source, question 81);
/// replaced by the real function when `fs-forms-layout` is pinned.
#[must_use]
pub fn schemes_rule(
    basic: Basic,
    list: Option<&[String]>,
    elem: &str,
    path: &str,
) -> Option<crate::coded::Coded> {
    if basic.has_schemes() && list.is_none_or(<[String]>::is_empty) {
        Some(
            crate::coded::Coded::new("layout-error-schemes-missing")
                .of(crate::coded::Family::Layout)
                .because(crate::coded::Reason::SchemesMissing)
                .with("elem", elem)
                .with("path", path),
        )
    } else {
        None
    }
}
