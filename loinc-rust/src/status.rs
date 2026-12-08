//! Term status (`STATUS`), per spec/04-term.md.

use crate::unknown::UnknownValue;
use std::fmt;
use std::str::FromStr;

/// Term status (`STATUS`) (spec/04 rule 3).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Status {
    /// `ACTIVE`: the term is current and may be used.
    Active,
    /// `TRIAL`: the term is experimental and may change.
    Trial,
    /// `DISCOURAGED`: the term should not be used for new data.
    Discouraged,
    /// `DEPRECATED`: the term must not be used; see its mapping.
    Deprecated,
}

impl Status {
    /// Every value, in declaration order.
    pub const ALL: [Self; 4] = [
        Self::Active,
        Self::Trial,
        Self::Discouraged,
        Self::Deprecated,
    ];

    /// The code as it appears in the LOINC table, e.g. `"ACTIVE"`.
    #[must_use]
    pub const fn code(self) -> &'static str {
        match self {
            Self::Active => "ACTIVE",
            Self::Trial => "TRIAL",
            Self::Discouraged => "DISCOURAGED",
            Self::Deprecated => "DEPRECATED",
        }
    }
}

impl FromStr for Status {
    type Err = UnknownValue;

    /// Parse the exact, case-sensitive code (spec/04 rule 5).
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::ALL
            .into_iter()
            .find(|v| v.code() == s)
            .ok_or_else(|| UnknownValue::new("status", s))
    }
}

impl fmt::Display for Status {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.code())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trips() {
        for v in Status::ALL {
            assert_eq!(v.code().parse::<Status>(), Ok(v));
            assert_eq!(v.to_string(), v.code());
        }
    }

    #[test]
    fn rejects_unknown_and_wrong_case() {
        let err = "nope".parse::<Status>().unwrap_err();
        assert_eq!(
            err,
            UnknownValue {
                kind: "status",
                found: "nope".to_owned()
            }
        );
        assert_eq!(err.to_string(), "unknown status \"nope\"");
        assert!(
            Status::ALL[0]
                .code()
                .to_lowercase()
                .parse::<Status>()
                .is_err()
                || Status::ALL[0].code().chars().all(|c| !c.is_alphabetic())
        );
    }
}
