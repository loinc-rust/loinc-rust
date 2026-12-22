//! The error for a coded value outside its closed set (spec/04 rule 5).

use std::error::Error;
use std::fmt;

/// A text value that is not one of the codes its type allows, such as a
/// `SCALE_TYP` of `"Quantity"` or a `STATUS` of `"RETIRED"`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UnknownValue {
    /// What was being parsed, e.g. `"scale"` or `"status"`.
    pub kind: &'static str,
    /// The text that was found.
    pub found: String,
}

impl UnknownValue {
    pub(crate) fn new(kind: &'static str, found: &str) -> Self {
        Self {
            kind,
            found: found.to_owned(),
        }
    }
}

impl fmt::Display for UnknownValue {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "unknown {} {:?}", self.kind, self.found)
    }
}

impl Error for UnknownValue {}
