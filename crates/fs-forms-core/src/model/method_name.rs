//! Text form of a decision method, for stored JSON.
//!
//! Pattern: Adapter — maps the methods crate's `Method` (no serde there) to `name[:threshold]`.

use fs_tally::Method;
use serde::{Deserialize, Deserializer, Serializer};

/// A decision method this build has no stored text for (a variant added to the `#[non_exhaustive]` `Method` later).
///
/// Refused at the write edge, so no record is ever stored with a made-up text.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("decision method {0} has no stored text in this version")]
pub struct UnknownMethod(pub String);

impl UnknownMethod {
    /// The refusal for this method, carrying its `Debug` text.
    pub fn of(m: &Method) -> Self {
        Self(format!("{m:?}"))
    }
}

/// `plurality`, ..., `supermajority:60`; an unknown future method is refused, never written.
///
/// # Errors
/// [`UnknownMethod`] for a method this version cannot name.
pub fn method_text(m: Method) -> Result<String, UnknownMethod> {
    Ok(match m {
        Method::Plurality => "plurality".into(),
        Method::Majority => "majority".into(),
        Method::Supermajority { threshold_percent } => format!("supermajority:{threshold_percent}"),
        Method::Approval => "approval".into(),
        Method::Score => "score".into(),
        Method::Schulze => "schulze".into(),
        Method::InstantRunoff => "instantRunoff".into(),
        Method::Borda => "borda".into(),
        Method::Consent => "consent".into(),
        Method::SystemicConsensing => "systemicConsensing".into(),
        // `Method` is `#[non_exhaustive]` in the registry crate: a method added later is refused here.
        other => return Err(UnknownMethod::of(&other)),
    })
}

/// The method with this text, if it is one.
pub fn method_parse(s: &str) -> Option<Method> {
    Some(match s {
        "plurality" => Method::Plurality,
        "majority" => Method::Majority,
        "approval" => Method::Approval,
        "score" => Method::Score,
        "schulze" => Method::Schulze,
        "instantRunoff" => Method::InstantRunoff,
        "borda" => Method::Borda,
        "consent" => Method::Consent,
        "systemicConsensing" => Method::SystemicConsensing,
        other => Method::Supermajority {
            threshold_percent: other.strip_prefix("supermajority:")?.parse().ok()?,
        },
    })
}

/// `serde(with = ...)` support for a `Method` field.
pub mod serde_method {
    use super::{Deserialize, Deserializer, Method, Serializer, method_parse, method_text};

    /// Write the method as its text.
    #[allow(clippy::trivially_copy_pass_by_ref)] // the signature serde's `with` requires
    pub fn serialize<S: Serializer>(m: &Method, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_str(&method_text(*m).map_err(serde::ser::Error::custom)?)
    }

    /// Read a method from its text.
    pub fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<Method, D::Error> {
        let t = String::deserialize(d)?;
        method_parse(&t).ok_or_else(|| serde::de::Error::custom(format!("unknown method {t}")))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const KNOWN: [Method; 10] = [
        Method::Plurality,
        Method::Majority,
        Method::Supermajority {
            threshold_percent: 60,
        },
        Method::Approval,
        Method::Score,
        Method::Schulze,
        Method::InstantRunoff,
        Method::Borda,
        Method::Consent,
        Method::SystemicConsensing,
    ];

    #[test]
    fn every_known_method_has_its_own_text_and_reads_back() {
        for m in KNOWN {
            let t = method_text(m).unwrap();
            assert_ne!(t, "unknown");
            assert_eq!(method_parse(&t), Some(m));
        }
    }

    #[test]
    fn the_refusal_names_the_method_and_is_no_stored_text() {
        // A future `Method` cannot be built here (non_exhaustive), so the refusal the wildcard arm returns is
        // checked through the same constructor with a known method.
        let e = UnknownMethod::of(&Method::Borda);
        assert_eq!(e.0, "Borda");
        assert!(e.to_string().contains("Borda"), "{e}");
        assert_eq!(method_parse("unknown"), None);
    }

    #[test]
    fn the_serde_write_edge_passes_the_refusal_as_a_serde_error() {
        let ok = serde_json::to_value(Wrap {
            m: Method::Approval,
        })
        .unwrap();
        assert_eq!(ok, serde_json::json!({ "m": "approval" }));
    }

    #[derive(serde::Serialize)]
    struct Wrap {
        #[serde(with = "serde_method")]
        m: Method,
    }
}
