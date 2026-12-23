//! The six axes of a LOINC term and its fully specified name, per
//! spec/03-parts.md.

use crate::scale::Scale;
use crate::unknown::UnknownValue;
use std::error::Error;
use std::fmt;

/// One of the six axes (parts) that define a LOINC term (spec/03 rule 1).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Axis {
    /// The substance or attribute measured, e.g. `Glucose`.
    Component,
    /// The kind of quantity, e.g. `MCnc` (mass concentration).
    Property,
    /// The interval of the observation, e.g. `Pt` (a point in time).
    Time,
    /// The specimen or thing observed, e.g. `Ser/Plas`.
    System,
    /// The type of result, e.g. `Qn` (quantitative).
    Scale,
    /// How the observation was made, when that changes its meaning.
    Method,
}

impl Axis {
    /// Every axis, in fully-specified-name order.
    pub const ALL: [Self; 6] = [
        Self::Component,
        Self::Property,
        Self::Time,
        Self::System,
        Self::Scale,
        Self::Method,
    ];

    /// The LOINC table column holding this axis, e.g. `"TIME_ASPCT"`.
    #[must_use]
    pub const fn column(self) -> &'static str {
        match self {
            Self::Component => "COMPONENT",
            Self::Property => "PROPERTY",
            Self::Time => "TIME_ASPCT",
            Self::System => "SYSTEM",
            Self::Scale => "SCALE_TYP",
            Self::Method => "METHOD_TYP",
        }
    }

    /// A human-readable name, e.g. `"component"`.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Component => "component",
            Self::Property => "property",
            Self::Time => "time",
            Self::System => "system",
            Self::Scale => "scale",
            Self::Method => "method",
        }
    }
}

impl fmt::Display for Axis {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

/// The six parts of a LOINC term (spec/03 rule 1). Every part but the
/// method is required.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Parts {
    /// What is measured, e.g. `Glucose`.
    pub component: String,
    /// The kind of quantity, e.g. `MCnc`.
    pub property: String,
    /// The timing, e.g. `Pt`.
    pub time: String,
    /// The specimen or setting, e.g. `Ser/Plas`.
    pub system: String,
    /// The type of result.
    pub scale: Scale,
    /// The method, if it matters to interpretation.
    pub method: Option<String>,
}

/// Why a fully specified name could not be split into parts (spec/03 rule 5).
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum PartsError {
    /// The name did not have 5 or 6 colon-separated parts.
    PartCount {
        /// How many parts it had.
        found: usize,
    },
    /// A required part was empty.
    EmptyPart {
        /// The empty axis.
        axis: Axis,
    },
    /// The scale part is not a known scale.
    Scale(UnknownValue),
}

impl fmt::Display for PartsError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::PartCount { found } => write!(
                f,
                "a fully specified name has 5 or 6 ':'-separated parts, found {found}"
            ),
            Self::EmptyPart { axis } => write!(f, "the {axis} part is empty"),
            Self::Scale(e) => e.fmt(f),
        }
    }
}

impl Error for PartsError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Scale(e) => Some(e),
            Self::PartCount { .. } | Self::EmptyPart { .. } => None,
        }
    }
}

impl Parts {
    /// The value on one axis: the scale as its code, and `None` only for
    /// an absent method.
    #[must_use]
    pub fn get(&self, axis: Axis) -> Option<&str> {
        match axis {
            Axis::Component => Some(&self.component),
            Axis::Property => Some(&self.property),
            Axis::Time => Some(&self.time),
            Axis::System => Some(&self.system),
            Axis::Scale => Some(self.scale.code()),
            Axis::Method => self.method.as_deref().filter(|m| !m.is_empty()),
        }
    }

    /// The fully specified name: the parts joined by `:`, with the method
    /// last and only when present, e.g. `Glucose:MCnc:Pt:Ser/Plas:Qn`
    /// (spec/03 rule 4).
    #[must_use]
    pub fn fully_specified_name(&self) -> String {
        self.to_string()
    }

    /// Split a fully specified name into its parts, trimming each one
    /// (spec/03 rule 5).
    ///
    /// A part that itself contains `:` makes the name ambiguous; read the
    /// six table columns instead when they are available.
    ///
    /// # Errors
    ///
    /// See [`PartsError`].
    pub fn parse_fully_specified_name(name: &str) -> Result<Self, PartsError> {
        let pieces: Vec<&str> = name.split(':').map(str::trim).collect();
        let (required, method) = match pieces.as_slice() {
            [c, p, t, s, sc] => ([*c, *p, *t, *s, *sc], None),
            [c, p, t, s, sc, m] => ([*c, *p, *t, *s, *sc], Some(*m)),
            other => return Err(PartsError::PartCount { found: other.len() }),
        };
        for (text, axis) in required.iter().zip(Axis::ALL) {
            if text.is_empty() {
                return Err(PartsError::EmptyPart { axis });
            }
        }
        let [component, property, time, system, scale] = required;
        Ok(Self {
            component: component.to_owned(),
            property: property.to_owned(),
            time: time.to_owned(),
            system: system.to_owned(),
            scale: scale.parse().map_err(PartsError::Scale)?,
            method: method.filter(|m| !m.is_empty()).map(str::to_owned),
        })
    }
}

impl fmt::Display for Parts {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{}:{}:{}:{}:{}",
            self.component, self.property, self.time, self.system, self.scale
        )?;
        if let Some(method) = self.get(Axis::Method) {
            write!(f, ":{method}")?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn glucose() -> Parts {
        Parts {
            component: "Glucose".to_owned(),
            property: "MCnc".to_owned(),
            time: "Pt".to_owned(),
            system: "Ser/Plas".to_owned(),
            scale: Scale::Quantitative,
            method: None,
        }
    }

    #[test]
    fn fsn_round_trip_without_method() {
        let parts = glucose();
        assert_eq!(parts.fully_specified_name(), "Glucose:MCnc:Pt:Ser/Plas:Qn");
        assert_eq!(
            Parts::parse_fully_specified_name("Glucose:MCnc:Pt:Ser/Plas:Qn"),
            Ok(parts)
        );
    }

    #[test]
    fn fsn_round_trip_with_method() {
        let mut parts = glucose();
        parts.method = Some("Test strip.manual".to_owned());
        let name = parts.fully_specified_name();
        assert_eq!(name, "Glucose:MCnc:Pt:Ser/Plas:Qn:Test strip.manual");
        assert_eq!(Parts::parse_fully_specified_name(&name), Ok(parts));
        // A trailing empty method means no method.
        assert_eq!(
            Parts::parse_fully_specified_name("Glucose:MCnc:Pt:Ser/Plas:Qn:"),
            Ok(glucose())
        );
        let mut empty_method = glucose();
        empty_method.method = Some(String::new());
        assert_eq!(empty_method.get(Axis::Method), None);
        assert_eq!(
            empty_method.fully_specified_name(),
            "Glucose:MCnc:Pt:Ser/Plas:Qn"
        );
    }

    #[test]
    fn fsn_errors() {
        let count_err = Parts::parse_fully_specified_name("Glucose:MCnc:Pt").unwrap_err();
        assert_eq!(count_err, PartsError::PartCount { found: 3 });
        assert_eq!(
            count_err.to_string(),
            "a fully specified name has 5 or 6 ':'-separated parts, found 3"
        );
        assert_eq!(
            Parts::parse_fully_specified_name("a:b:c:d:Qn:f:g"),
            Err(PartsError::PartCount { found: 7 })
        );
        let empty_err = Parts::parse_fully_specified_name("Glucose::Pt:Ser/Plas:Qn").unwrap_err();
        assert_eq!(
            empty_err,
            PartsError::EmptyPart {
                axis: Axis::Property
            }
        );
        assert_eq!(empty_err.to_string(), "the property part is empty");
        let err =
            Parts::parse_fully_specified_name("Glucose:MCnc:Pt:Ser/Plas:Quantity").unwrap_err();
        assert_eq!(err.to_string(), "unknown scale \"Quantity\"");
        assert!(err.source().is_some());
        assert!(empty_err.source().is_none());
    }

    #[test]
    fn fsn_parts_are_trimmed() {
        // spec/03 rule 5.
        assert_eq!(
            Parts::parse_fully_specified_name(" Glucose : MCnc:Pt :Ser/Plas: Qn : "),
            Ok(glucose())
        );
        assert_eq!(
            Parts::parse_fully_specified_name("Glucose: :Pt:Ser/Plas:Qn"),
            Err(PartsError::EmptyPart {
                axis: Axis::Property
            })
        );
    }

    #[test]
    fn get_each_axis() {
        let parts = glucose();
        let values: Vec<Option<&str>> = Axis::ALL.iter().map(|a| parts.get(*a)).collect();
        assert_eq!(
            values,
            [
                Some("Glucose"),
                Some("MCnc"),
                Some("Pt"),
                Some("Ser/Plas"),
                Some("Qn"),
                None
            ]
        );
        assert_eq!(
            Axis::ALL.map(Axis::column),
            [
                "COMPONENT",
                "PROPERTY",
                "TIME_ASPCT",
                "SYSTEM",
                "SCALE_TYP",
                "METHOD_TYP"
            ]
        );
        assert_eq!(
            Axis::ALL.map(Axis::name),
            ["component", "property", "time", "system", "scale", "method"]
        );
        assert_eq!(Axis::Method.to_string(), "method");
    }
}
