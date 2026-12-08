//! Prefixed LOINC codes: parts (`LP`), answers (`LA`), answer lists
//! (`LL`), and groups (`LG`), per spec/02-prefixed-code.md.

use crate::code::{CodeError, parse_check, parse_item};
use std::fmt;
use std::str::FromStr;

/// What a prefixed code identifies (spec/02 rule 1).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum CodePrefix {
    /// `LP`: a LOINC part, such as a component or a system.
    Part,
    /// `LA`: an answer in an answer list.
    Answer,
    /// `LL`: an answer list.
    AnswerList,
    /// `LG`: a LOINC group.
    Group,
}

impl CodePrefix {
    /// Every prefix, in declaration order.
    pub const ALL: [Self; 4] = [Self::Part, Self::Answer, Self::AnswerList, Self::Group];

    /// The two-letter prefix, e.g. `"LP"`.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Part => "LP",
            Self::Answer => "LA",
            Self::AnswerList => "LL",
            Self::Group => "LG",
        }
    }
}

impl fmt::Display for CodePrefix {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// A prefixed LOINC code such as `LP14082-9` or `LA6576-8`.
///
/// Only the syntax is checked: the check digit is kept as given, because
/// LOINC does not publish the check-digit rule for prefixed codes
/// (spec/02 rule 3).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct PrefixedCode {
    prefix: CodePrefix,
    item: u32,
    check: u8,
}

impl PrefixedCode {
    /// Parse a prefixed code (spec/02 rule 2).
    ///
    /// # Errors
    ///
    /// [`CodeError::UnknownPrefix`] for a prefix other than `LP`, `LA`,
    /// `LL`, or `LG`, and otherwise as for [`crate::LoincCode::parse`],
    /// except that a check digit is never a mismatch.
    pub fn parse(s: &str) -> Result<Self, CodeError> {
        if s.is_empty() {
            return Err(CodeError::Empty);
        }
        let prefix = CodePrefix::ALL
            .into_iter()
            .find(|p| s.starts_with(p.as_str()))
            .ok_or_else(|| CodeError::UnknownPrefix {
                found: s.chars().take_while(|c| !c.is_ascii_digit()).collect(),
            })?;
        let rest = s.get(prefix.as_str().len()..).unwrap_or("");
        let (item_text, check_text) = rest.split_once('-').ok_or(CodeError::MissingHyphen)?;
        let item = parse_item(item_text)?;
        let check = parse_check(check_text)?;
        Ok(Self {
            prefix,
            item,
            check,
        })
    }

    /// What this code identifies.
    #[must_use]
    pub const fn prefix(self) -> CodePrefix {
        self.prefix
    }

    /// The item number: `14082` for `LP14082-9`.
    #[must_use]
    pub const fn item(self) -> u32 {
        self.item
    }

    /// The check digit as given: `9` for `LP14082-9`.
    #[must_use]
    pub const fn check_digit(self) -> u8 {
        self.check
    }
}

impl FromStr for PrefixedCode {
    type Err = CodeError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::parse(s)
    }
}

impl fmt::Display for PrefixedCode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}{}-{}", self.prefix, self.item, self.check)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trips_each_prefix() {
        for (s, prefix) in [
            ("LP14082-9", CodePrefix::Part),
            ("LA6576-8", CodePrefix::Answer),
            ("LL360-9", CodePrefix::AnswerList),
            ("LG10990-6", CodePrefix::Group),
        ] {
            let code = PrefixedCode::parse(s).unwrap();
            assert_eq!(code.prefix(), prefix);
            assert_eq!(code.to_string(), s);
        }
        let code: PrefixedCode = "LP14082-9".parse().unwrap();
        assert_eq!((code.item(), code.check_digit()), (14082, 9));
    }

    #[test]
    fn errors() {
        assert_eq!(PrefixedCode::parse(""), Err(CodeError::Empty));
        assert_eq!(
            PrefixedCode::parse("LX123-4"),
            Err(CodeError::UnknownPrefix {
                found: "LX".to_owned()
            })
        );
        assert_eq!(
            PrefixedCode::parse("8480-6"),
            Err(CodeError::UnknownPrefix {
                found: String::new()
            })
        );
        assert_eq!(PrefixedCode::parse("LP123"), Err(CodeError::MissingHyphen));
        assert_eq!(PrefixedCode::parse("LP-1"), Err(CodeError::EmptyItem));
        assert_eq!(PrefixedCode::parse("LP0123-1"), Err(CodeError::LeadingZero));
        assert_eq!(
            PrefixedCode::parse("LP123-12"),
            Err(CodeError::CheckDigitLength { found: 2 })
        );
    }
}
