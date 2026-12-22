//! One LOINC term: one row of the LOINC table, per spec/04-term.md.

use crate::class_type::ClassType;
use crate::code::LoincCode;
use crate::parts::Parts;
use crate::status::Status;

/// A LOINC term: its code, six parts, classification, status, and names
/// (spec/04 rule 1).
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct LoincTerm {
    /// The term's code (`LOINC_NUM`).
    pub code: LoincCode,
    /// The six axes (`COMPONENT` .. `METHOD_TYP`).
    pub parts: Parts,
    /// The class (`CLASS`), e.g. `CHEM` or `HEM/BC`.
    pub class: String,
    /// The class type (`CLASSTYPE`).
    pub class_type: ClassType,
    /// The status (`STATUS`).
    pub status: Status,
    /// The long common name (`LONG_COMMON_NAME`), e.g.
    /// `Glucose [Mass/volume] in Serum or Plasma`.
    pub long_common_name: String,
    /// The short name (`SHORTNAME`), e.g. `Glucose SerPl-mCnc`.
    pub short_name: Option<String>,
    /// The display name (`DisplayName`).
    pub display_name: Option<String>,
    /// The consumer-friendly name (`CONSUMER_NAME`).
    pub consumer_name: Option<String>,
    /// Example UCUM units (`EXAMPLE_UCUM_UNITS`), e.g. `mg/dL`.
    pub example_ucum_units: Option<String>,
    /// Whether the term is an order, an observation, or both
    /// (`ORDER_OBS`), e.g. `Both`.
    pub order_obs: Option<String>,
    /// Synonyms (`RELATEDNAMES2`), split on `;` and trimmed
    /// (spec/04 rule 6).
    pub related_names: Vec<String>,
}

impl LoincTerm {
    /// The fully specified name, e.g. `Glucose:MCnc:Pt:Ser/Plas:Qn`.
    #[must_use]
    pub fn fully_specified_name(&self) -> String {
        self.parts.fully_specified_name()
    }

    /// Whether the term's status is [`Status::Active`].
    #[must_use]
    pub fn is_active(&self) -> bool {
        self.status == Status::Active
    }

    /// The best available human-readable name: the display name, else the
    /// long common name (spec/04 rule 7).
    #[must_use]
    pub fn name(&self) -> &str {
        self.display_name
            .as_deref()
            .unwrap_or(self.long_common_name.as_str())
    }
}

/// Split a `RELATEDNAMES2` value into trimmed, non-empty synonyms.
pub(crate) fn split_related_names(text: &str) -> Vec<String> {
    text.split(';')
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_owned)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn related_names_split() {
        assert_eq!(split_related_names(" BP ; ; Systolic;"), ["BP", "Systolic"]);
        assert!(split_related_names("").is_empty());
    }

    #[test]
    fn status_activity() {
        let mut term = LoincTerm {
            code: "8480-6".parse().unwrap(),
            parts: Parts {
                component: "Intravascular systolic".to_owned(),
                property: "Pres".to_owned(),
                time: "Pt".to_owned(),
                system: "Arterial system".to_owned(),
                scale: crate::Scale::Quantitative,
                method: None,
            },
            class: "BP.ATOM".to_owned(),
            class_type: ClassType::Clinical,
            status: Status::Active,
            long_common_name: "Systolic blood pressure".to_owned(),
            short_name: None,
            display_name: None,
            consumer_name: None,
            example_ucum_units: None,
            order_obs: None,
            related_names: Vec::new(),
        };
        for status in Status::ALL {
            term.status = status;
            assert_eq!(term.is_active(), status == Status::Active);
        }
    }
}
