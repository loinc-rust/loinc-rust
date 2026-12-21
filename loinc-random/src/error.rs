//! Why generation can fail (spec/10 rule 3).

use loinc_rust::CodeError;
use std::error::Error;
use std::fmt;

/// Why [`crate::generate`] or a code generator could not produce what was
/// asked for. Generation never panics: every limit is an error.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum RandomError {
    /// More distinct codes were requested than the fictional item range
    /// holds (spec/10 rule 3).
    TooMany {
        /// What was requested, such as `"terms"` or `"LP codes"`.
        what: &'static str,
        /// How many were requested.
        requested: usize,
        /// The most that can be generated.
        max: usize,
    },
    /// A code could not be built. This does not happen for items inside
    /// [`crate::FICTIONAL_ITEMS`]; it is kept so that no internal error is
    /// ever turned into a panic.
    Code(CodeError),
}

impl fmt::Display for RandomError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::TooMany {
                what,
                requested,
                max,
            } => write!(
                f,
                "cannot generate {requested} {what}: the fictional item range holds at most {max}"
            ),
            Self::Code(e) => write!(f, "cannot build a code: {e}"),
        }
    }
}

impl Error for RandomError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Code(e) => Some(e),
            Self::TooMany { .. } => None,
        }
    }
}

impl From<CodeError> for RandomError {
    fn from(e: CodeError) -> Self {
        Self::Code(e)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn messages_and_sources() {
        let too_many = RandomError::TooMany {
            what: "terms",
            requested: 2_000_000,
            max: 1_000_000,
        };
        assert_eq!(
            too_many.to_string(),
            "cannot generate 2000000 terms: the fictional item range holds at most 1000000"
        );
        assert!(too_many.source().is_none());
        let code = RandomError::from(CodeError::ItemOutOfRange { item: 0 });
        assert_eq!(
            code.to_string(),
            "cannot build a code: LOINC item number 0 is outside 1..=9999999"
        );
        assert!(code.source().is_some());
    }
}
