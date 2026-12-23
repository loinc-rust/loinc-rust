//! The scale axis (`SCALE_TYP`), per spec/03-parts.md.

use crate::unknown::UnknownValue;
use std::fmt;
use std::str::FromStr;

/// The scale axis (`SCALE_TYP`) (spec/03 rule 3).
///
/// A later LOINC release may add a scale, so a `match` needs a wildcard arm:
///
/// ```
/// use loinc_core::Scale;
///
/// fn is_number(scale: Scale) -> bool {
///     match scale {
///         Scale::Quantitative | Scale::SemiQuantitative => true,
///         _ => false,
///     }
/// }
/// assert!(is_number("Qn".parse()?));
/// # Ok::<(), loinc_core::UnknownValue>(())
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum Scale {
    /// `Qn`: a number, usually with units.
    Quantitative,
    /// `Ord`: one of an ordered set, such as negative / positive.
    Ordinal,
    /// `OrdQn`: either a number or an ordinal value.
    QuantitativeOrOrdinal,
    /// `SemiQn`: a discrete interval or titer, between ordinal and quantitative.
    SemiQuantitative,
    /// `Nom`: one of an unordered set, such as an organism name.
    Nominal,
    /// `Nar`: free text.
    Narrative,
    /// `Multi`: many results of different scales, such as an image or a panel.
    Multi,
    /// `Doc`: a clinical document.
    Document,
    /// `Set`: a set of other terms, used for clinical attachments.
    Set,
    /// `-`: no scale, used by panels and other non-result terms.
    Unspecified,
    /// `*`: a variable scale, not fixed to one scale type.
    Variable,
}

impl Scale {
    /// Every value, in declaration order. A slice, so that its type stays the
    /// same when a scale is added.
    pub const ALL: &'static [Self] = &[
        Self::Quantitative,
        Self::Ordinal,
        Self::QuantitativeOrOrdinal,
        Self::SemiQuantitative,
        Self::Nominal,
        Self::Narrative,
        Self::Multi,
        Self::Document,
        Self::Set,
        Self::Unspecified,
        Self::Variable,
    ];

    /// The code as it appears in the LOINC table, e.g. `"Qn"`.
    #[must_use]
    pub const fn code(self) -> &'static str {
        match self {
            Self::Quantitative => "Qn",
            Self::Ordinal => "Ord",
            Self::QuantitativeOrOrdinal => "OrdQn",
            Self::SemiQuantitative => "SemiQn",
            Self::Nominal => "Nom",
            Self::Narrative => "Nar",
            Self::Multi => "Multi",
            Self::Document => "Doc",
            Self::Set => "Set",
            Self::Unspecified => "-",
            Self::Variable => "*",
        }
    }
}

impl FromStr for Scale {
    type Err = UnknownValue;

    /// Parse the exact, case-sensitive code (spec/04 rule 5).
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::ALL
            .iter()
            .copied()
            .find(|v| v.code() == s)
            .ok_or_else(|| UnknownValue::new("scale", s))
    }
}

impl fmt::Display for Scale {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.code())
    }
}

/// spec/03 rule 3: outside this crate, a `match` on every scale does not
/// compile without a wildcard arm.
///
/// ```compile_fail,E0004
/// use loinc_core::Scale;
///
/// fn code(scale: Scale) -> &'static str {
///     match scale {
///         Scale::Quantitative => "Qn",
///         Scale::Ordinal => "Ord",
///         Scale::QuantitativeOrOrdinal => "OrdQn",
///         Scale::SemiQuantitative => "SemiQn",
///         Scale::Nominal => "Nom",
///         Scale::Narrative => "Nar",
///         Scale::Multi => "Multi",
///         Scale::Document => "Doc",
///         Scale::Set => "Set",
///         Scale::Unspecified => "-",
///         Scale::Variable => "*",
///     }
/// }
/// ```
#[cfg(doctest)]
struct MatchNeedsWildcard;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trips() {
        let codes: Vec<&str> = Scale::ALL.iter().map(|v| v.code()).collect();
        assert_eq!(
            codes,
            [
                "Qn", "Ord", "OrdQn", "SemiQn", "Nom", "Nar", "Multi", "Doc", "Set", "-", "*",
            ]
        );
        for &v in Scale::ALL {
            assert_eq!(v.code().parse::<Scale>(), Ok(v));
            assert_eq!(v.to_string(), v.code());
        }
    }

    #[test]
    fn rejects_unknown_and_wrong_case() {
        let err = "nope".parse::<Scale>().unwrap_err();
        assert_eq!(
            err,
            UnknownValue {
                kind: "scale",
                found: "nope".to_owned()
            }
        );
        assert_eq!(err.to_string(), "unknown scale \"nope\"");
        assert!("qn".parse::<Scale>().is_err());
    }
}
