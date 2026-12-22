//! Term class type (`CLASSTYPE`), per spec/04-term.md.

use crate::unknown::UnknownValue;
use std::fmt;
use std::str::FromStr;

/// Term class type (`CLASSTYPE`) (spec/04 rule 4).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ClassType {
    /// `1`: laboratory terms.
    Laboratory,
    /// `2`: clinical terms, such as vital signs and documents.
    Clinical,
    /// `3`: claims attachment terms.
    ClaimsAttachments,
    /// `4`: survey and assessment instrument terms.
    Surveys,
}

impl ClassType {
    /// Every value, in declaration order.
    pub const ALL: [Self; 4] = [
        Self::Laboratory,
        Self::Clinical,
        Self::ClaimsAttachments,
        Self::Surveys,
    ];

    /// The code as it appears in the LOINC table, e.g. `"1"`.
    #[must_use]
    pub const fn code(self) -> &'static str {
        match self {
            Self::Laboratory => "1",
            Self::Clinical => "2",
            Self::ClaimsAttachments => "3",
            Self::Surveys => "4",
        }
    }
}

impl FromStr for ClassType {
    type Err = UnknownValue;

    /// Parse the exact, case-sensitive code (spec/04 rule 5).
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::ALL
            .into_iter()
            .find(|v| v.code() == s)
            .ok_or_else(|| UnknownValue::new("class type", s))
    }
}

impl fmt::Display for ClassType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.code())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trips() {
        for v in ClassType::ALL {
            assert_eq!(v.code().parse::<ClassType>(), Ok(v));
            assert_eq!(v.to_string(), v.code());
        }
    }

    #[test]
    fn rejects_unknown_and_wrong_case() {
        let err = "nope".parse::<ClassType>().unwrap_err();
        assert_eq!(
            err,
            UnknownValue {
                kind: "class type",
                found: "nope".to_owned()
            }
        );
        assert_eq!(err.to_string(), "unknown class type \"nope\"");
        assert!(
            ClassType::ALL[0]
                .code()
                .to_lowercase()
                .parse::<ClassType>()
                .is_err()
                || ClassType::ALL[0].code().chars().all(|c| !c.is_alphabetic())
        );
    }
}
