//! Prefixed LOINC codes: parts (`LP`), answers (`LA`), answer lists
//! (`LL`), and groups (`LG`), per spec/02-prefixed-code.md.

use crate::code::{CodeError, MAX_ITEM, mod10, parse_check, parse_item};
use crate::unknown::UnknownValue;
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

impl FromStr for CodePrefix {
    type Err = UnknownValue;

    /// Parse the exact, case-sensitive prefix code (spec/02 rule 1, spec/04 rule 5).
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::ALL
            .into_iter()
            .find(|v| v.as_str() == s)
            .ok_or_else(|| UnknownValue::new("code prefix", s))
    }
}

/// A prefixed LOINC code such as `LP14082-9` or `LA6576-8`.
///
/// Parsing checks syntax and keeps the supplied check digit (spec/02 rule 3).
/// Use [`Self::has_valid_check_digit`] for optional checksum verification.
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
                found: s
                    .chars()
                    .take_while(|c| !c.is_ascii_digit() && *c != '-')
                    .collect(),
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

    /// Build the code for a prefix and item number, computing its check
    /// digit from both (spec/02 rule 6): `from_item(CodePrefix::Part, 14082)`
    /// is `LP14082-9`. The result always passes
    /// [`Self::has_valid_check_digit`].
    ///
    /// ```
    /// use loinc_rust::{CodePrefix, PrefixedCode};
    /// let part = PrefixedCode::from_item(CodePrefix::Part, 14082)?;
    /// assert_eq!(part.to_string(), "LP14082-9");
    /// assert!(part.has_valid_check_digit());
    /// # Ok::<(), loinc_rust::CodeError>(())
    /// ```
    ///
    /// # Errors
    ///
    /// [`CodeError::ItemOutOfRange`] for 0 or anything above
    /// [`crate::code::MAX_ITEM`].
    pub fn from_item(prefix: CodePrefix, item: u32) -> Result<Self, CodeError> {
        if item == 0 || item > MAX_ITEM {
            return Err(CodeError::ItemOutOfRange { item });
        }
        let digits = item.to_string();
        let body = prefix.as_str().bytes().chain(digits.bytes());
        let check = mod10(body).ok_or(CodeError::ItemOutOfRange { item })?;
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

    /// Check the digit using both prefix letters and the item number
    /// (LOINC Users' Guide Appendix C.2, spec/02 rule 4). A matching
    /// checksum does not establish that the code appears in a release.
    ///
    /// ```
    /// use loinc_rust::PrefixedCode;
    /// assert!(PrefixedCode::parse("LP14082-9")?.has_valid_check_digit());
    /// assert!(!PrefixedCode::parse("LP14082-0")?.has_valid_check_digit());
    /// # Ok::<(), loinc_rust::CodeError>(())
    /// ```
    #[must_use]
    pub fn has_valid_check_digit(self) -> bool {
        let body = self.prefix.as_str().bytes();
        mod10(body.chain(self.item.to_string().bytes())) == Some(self.check)
    }
}

impl FromStr for PrefixedCode {
    type Err = CodeError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::parse(s)
    }
}

impl TryFrom<&str> for PrefixedCode {
    type Error = CodeError;

    fn try_from(s: &str) -> Result<Self, Self::Error> {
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
    fn verifies_published_digits_without_enforcing_them_on_parse() {
        // spec/02 rule 3 and rule 4. Published examples are linked in spec/02.
        for (published, altered) in [
            ("LP14082-9", "LP14082-0"),
            ("LA6576-8", "LA6576-9"),
            ("LL360-9", "LL360-0"),
            ("LG10990-6", "LG10990-7"),
        ] {
            assert!(
                PrefixedCode::parse(published)
                    .unwrap()
                    .has_valid_check_digit(),
                "{published}"
            );
            let code: PrefixedCode = altered.parse().unwrap();
            assert!(!code.has_valid_check_digit(), "{altered}");
            assert_eq!(code.to_string(), altered);
        }
    }

    #[test]
    fn from_item_computes_the_published_digit() {
        // spec/02 rule 6, checked against the published examples of rule 4.
        for (prefix, item, published) in [
            (CodePrefix::Part, 14_082, "LP14082-9"),
            (CodePrefix::Answer, 6_576, "LA6576-8"),
            (CodePrefix::AnswerList, 360, "LL360-9"),
            (CodePrefix::Group, 10_990, "LG10990-6"),
        ] {
            let code = PrefixedCode::from_item(prefix, item).unwrap();
            assert_eq!(code.to_string(), published);
            assert_eq!(PrefixedCode::parse(published), Ok(code));
            assert!(code.has_valid_check_digit());
        }
        let max = PrefixedCode::from_item(CodePrefix::Group, MAX_ITEM).unwrap();
        assert!(max.has_valid_check_digit());
        assert_eq!(
            PrefixedCode::from_item(CodePrefix::Part, 0),
            Err(CodeError::ItemOutOfRange { item: 0 })
        );
        assert_eq!(
            PrefixedCode::from_item(CodePrefix::Answer, MAX_ITEM + 1),
            Err(CodeError::ItemOutOfRange { item: MAX_ITEM + 1 })
        );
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
        assert_eq!(
            PrefixedCode::parse("LX-1"),
            Err(CodeError::UnknownPrefix {
                found: "LX".to_owned()
            })
        );
        assert_eq!(
            PrefixedCode::parse("-1"),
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

    #[test]
    fn prefix_from_str_and_errors() {
        for prefix in CodePrefix::ALL {
            assert_eq!(prefix.as_str().parse::<CodePrefix>(), Ok(prefix));
        }
        let err = "lp".parse::<CodePrefix>().unwrap_err();
        assert_eq!(
            err,
            UnknownValue {
                kind: "code prefix",
                found: "lp".to_owned(),
            }
        );
        assert_eq!(err.to_string(), "unknown code prefix \"lp\"");
        assert!("LX".parse::<CodePrefix>().is_err());
        assert!("".parse::<CodePrefix>().is_err());
    }

    #[test]
    fn try_from_and_numeric_ordering() {
        // spec/02 rule 5
        assert_eq!(
            PrefixedCode::try_from("LP14082-9"),
            PrefixedCode::parse("LP14082-9")
        );
        assert!(PrefixedCode::try_from("bad").is_err());

        let mut same_prefix: Vec<PrefixedCode> = ["LP14082-9", "LP200-9", "LP100-1", "LP14082-0"]
            .into_iter()
            .map(|s| PrefixedCode::parse(s).unwrap())
            .collect();
        same_prefix.sort();
        let sorted: Vec<String> = same_prefix.iter().map(ToString::to_string).collect();
        assert_eq!(sorted, ["LP100-1", "LP200-9", "LP14082-0", "LP14082-9"]);

        let mut across_prefixes: Vec<PrefixedCode> = ["LG1-1", "LL1-1", "LA1-1", "LP14082-9"]
            .into_iter()
            .map(|s| PrefixedCode::parse(s).unwrap())
            .collect();
        across_prefixes.sort();
        let sorted: Vec<String> = across_prefixes.iter().map(ToString::to_string).collect();
        assert_eq!(sorted, ["LP14082-9", "LA1-1", "LL1-1", "LG1-1"]);
    }
}
