//! LOINC term codes (the `LOINC_NUM` column), per spec/01-loinc-code.md.

use std::error::Error;
use std::fmt;
use std::str::FromStr;

/// The most digits an item number may have (spec/01 rule 2).
pub const MAX_ITEM_DIGITS: usize = 7;

/// The largest item number with at most [`MAX_ITEM_DIGITS`] digits.
pub const MAX_ITEM: u32 = 9_999_999;

/// Published codes whose check digit does not match spec/01 rule 4, as
/// `(item, check digit)`, from LOINC Users' Guide Appendix C.1. Only
/// release-aware parsing accepts them (spec/01 rule 7).
const PUBLISHED_EXCEPTIONS: [(u32, u8); 14] = [
    (5_895, 7),
    (5_896, 5),
    (5_897, 3),
    (5_928, 1),
    (6_028, 3),
    (6_415, 5),
    (6_580, 7),
    (6_645, 7),
    (6_646, 5),
    (6_647, 3),
    (6_648, 1),
    (6_649, 9),
    (11_491, 6),
    (11_501, 6),
];

/// A LOINC term code such as `8480-6`: an item number, a hyphen, and a
/// mod-10 check digit (spec/01).
///
/// A `LoincCode` value has a valid check digit, unless it came from
/// [`LoincCode::parse_published`] and is one of the published exceptions
/// (spec/01 rule 7); [`LoincCode::has_valid_check_digit`] tells them apart.
/// Codes order by item number, then check digit, so sorted output is in
/// numeric, not string, order (spec/01 rule 6).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct LoincCode {
    item: u32,
    check: u8,
}

/// Why a string is not a valid LOINC code (spec/01 rule 5).
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum CodeError {
    /// The input was empty.
    Empty,
    /// There was no `-` between the item number and the check digit.
    MissingHyphen,
    /// Nothing came before the hyphen.
    EmptyItem,
    /// The item number had more than [`MAX_ITEM_DIGITS`] digits.
    TooLong {
        /// How many characters the item number had.
        digits: usize,
    },
    /// The item number started with `0`.
    LeadingZero,
    /// A character that is not an ASCII digit.
    NotADigit {
        /// The offending character.
        found: char,
    },
    /// The check digit segment was not exactly one character.
    CheckDigitLength {
        /// How many characters followed the hyphen.
        found: usize,
    },
    /// The check digit does not match the item number.
    CheckDigitMismatch {
        /// The check digit the item number requires.
        expected: u8,
        /// The check digit the input carried.
        found: u8,
    },
    /// An item number of zero or above [`MAX_ITEM`].
    ItemOutOfRange {
        /// The item number given.
        item: u32,
    },
    /// A prefixed code (spec/02) whose prefix is not `LP`, `LA`, `LL`,
    /// or `LG`.
    UnknownPrefix {
        /// The text before the item number.
        found: String,
    },
}

impl fmt::Display for CodeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Empty => f.write_str("empty LOINC code"),
            Self::MissingHyphen => f.write_str("LOINC code has no '-' before its check digit"),
            Self::EmptyItem => f.write_str("LOINC code has no item number"),
            Self::TooLong { digits } => write!(
                f,
                "LOINC item number has {digits} digits; at most {MAX_ITEM_DIGITS} are allowed"
            ),
            Self::LeadingZero => f.write_str("LOINC item number has a leading zero"),
            Self::NotADigit { found } => write!(f, "{found:?} is not a digit"),
            Self::CheckDigitLength { found } => {
                write!(
                    f,
                    "LOINC check digit must be one digit, found {found} characters"
                )
            }
            Self::CheckDigitMismatch { expected, found } => {
                write!(f, "LOINC check digit is {found}, expected {expected}")
            }
            Self::ItemOutOfRange { item } => {
                write!(f, "LOINC item number {item} is outside 1..={MAX_ITEM}")
            }
            Self::UnknownPrefix { found } => write!(f, "unknown LOINC code prefix {found:?}"),
        }
    }
}

impl Error for CodeError {}

/// Check an item number's syntax: 1 to 7 ASCII digits, no leading zero
/// (spec/01 rules 2-3). Returns the item number's value.
pub(crate) fn parse_item(item: &str) -> Result<u32, CodeError> {
    if item.is_empty() {
        return Err(CodeError::EmptyItem);
    }
    if let Some(found) = item.chars().find(|c| !c.is_ascii_digit()) {
        return Err(CodeError::NotADigit { found });
    }
    if item.len() > MAX_ITEM_DIGITS {
        return Err(CodeError::TooLong { digits: item.len() });
    }
    if item.starts_with('0') {
        return Err(CodeError::LeadingZero);
    }
    item.parse::<u32>()
        .map_err(|_| CodeError::TooLong { digits: item.len() })
}

/// Parse the single-character check digit segment after the hyphen.
pub(crate) fn parse_check(check: &str) -> Result<u8, CodeError> {
    let mut chars = check.chars();
    match (chars.next(), chars.next()) {
        (Some(c), None) => c
            .to_digit(10)
            .and_then(|d| u8::try_from(d).ok())
            .ok_or(CodeError::NotADigit { found: c }),
        _ => Err(CodeError::CheckDigitLength {
            found: check.chars().count(),
        }),
    }
}

/// Compute the LOINC mod-10 check digit for an item number written in
/// decimal, e.g. `check_digit("8480") == Ok(6)` (spec/01 rule 4).
///
/// # Errors
///
/// The item number must meet spec/01 rules 2-3; see [`CodeError`].
pub fn check_digit(item: &str) -> Result<u8, CodeError> {
    parse_item(item)?;
    mod10(item.bytes()).ok_or(CodeError::TooLong { digits: item.len() })
}

/// Input is a validated item number, optionally preceded by its two
/// prefix letters. The hyphen and supplied check digit are excluded.
pub(crate) fn mod10(body: impl DoubleEndedIterator<Item = u8>) -> Option<u8> {
    let total = body
        .rev()
        .enumerate()
        .try_fold(0_u8, |sum, (position, byte)| {
            let n = byte.checked_sub(b'0')?;
            // For digits this is the digit sum of 2*n (spec/01 rule 4).
            // The same formula extends to prefix letters (spec/02 rule 4).
            let weighted = if position.is_multiple_of(2) {
                n.checked_mul(2)?
                    .checked_sub(n.checked_div(5)?.checked_mul(9)?)?
            } else {
                n
            };
            sum.checked_add(weighted)
        })?;
    10_u8.checked_sub(total.checked_rem(10)?)?.checked_rem(10)
}

impl LoincCode {
    /// Parse a code such as `"8480-6"`, verifying its check digit
    /// (spec/01 rule 5). Equivalent to `s.parse()`.
    ///
    /// # Errors
    ///
    /// See [`CodeError`].
    pub fn parse(s: &str) -> Result<Self, CodeError> {
        if s.is_empty() {
            return Err(CodeError::Empty);
        }
        let (item_text, check_text) = s.split_once('-').ok_or(CodeError::MissingHyphen)?;
        let item = parse_item(item_text)?;
        let found = parse_check(check_text)?;
        let expected = check_digit(item_text)?;
        if found != expected {
            return Err(CodeError::CheckDigitMismatch { expected, found });
        }
        Ok(Self { item, check: found })
    }

    /// Parse a code as it appears in a LOINC release: like [`Self::parse`],
    /// but also accepting, exactly as written, the published codes whose
    /// check digit does not match (spec/01 rule 7), such as `11491-6`.
    ///
    /// # Errors
    ///
    /// See [`CodeError`]. Any check-digit mismatch not on the published list
    /// is still [`CodeError::CheckDigitMismatch`].
    pub fn parse_published(s: &str) -> Result<Self, CodeError> {
        match Self::parse(s) {
            Err(CodeError::CheckDigitMismatch { expected, found }) => s
                .split_once('-')
                .and_then(|(item, _)| item.parse::<u32>().ok())
                .filter(|&item| PUBLISHED_EXCEPTIONS.contains(&(item, found)))
                .map(|item| Self { item, check: found })
                .ok_or(CodeError::CheckDigitMismatch { expected, found }),
            other => other,
        }
    }

    /// Whether the check digit matches the item number (spec/01 rule 4).
    /// False only for the published exceptions (spec/01 rule 7).
    #[must_use]
    pub fn has_valid_check_digit(self) -> bool {
        check_digit(&self.item.to_string()) == Ok(self.check)
    }

    /// Whether this is one of the published codes whose check digit does not
    /// match (spec/01 rule 7).
    #[must_use]
    pub fn is_published_exception(self) -> bool {
        PUBLISHED_EXCEPTIONS.contains(&(self.item, self.check))
    }

    /// Build the code for an item number, computing its check digit:
    /// `from_item(8480)` is `8480-6`.
    ///
    /// # Errors
    ///
    /// [`CodeError::ItemOutOfRange`] for 0 or anything above [`MAX_ITEM`].
    pub fn from_item(item: u32) -> Result<Self, CodeError> {
        if item == 0 || item > MAX_ITEM {
            return Err(CodeError::ItemOutOfRange { item });
        }
        let check = check_digit(&item.to_string())?;
        Ok(Self { item, check })
    }

    /// The item number: `8480` for `8480-6`.
    #[must_use]
    pub const fn item(self) -> u32 {
        self.item
    }

    /// The check digit: `6` for `8480-6`.
    #[must_use]
    pub const fn check_digit(self) -> u8 {
        self.check
    }

    /// Whether `s` is a valid LOINC code, check digit included (strict:
    /// the published exceptions of spec/01 rule 7 are not valid).
    #[must_use]
    pub fn is_valid(s: &str) -> bool {
        Self::parse(s).is_ok()
    }
}

impl FromStr for LoincCode {
    type Err = CodeError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::parse(s)
    }
}

impl TryFrom<&str> for LoincCode {
    type Error = CodeError;

    fn try_from(s: &str) -> Result<Self, Self::Error> {
        Self::parse(s)
    }
}

impl fmt::Display for LoincCode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}-{}", self.item, self.check)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spec_worked_example() {
        // spec/01 rule 4: the LOINC Users' Guide example 12345 -> 5.
        assert_eq!(check_digit("12345"), Ok(5));
    }

    #[test]
    fn well_known_codes_round_trip() {
        for s in [
            "8480-6", "8462-4", "2345-7", "718-7", "8867-4", "29463-7", "8310-5", "1-8",
        ] {
            let code: LoincCode = s.parse().unwrap();
            assert_eq!(code.to_string(), s);
            assert_eq!(LoincCode::from_item(code.item()).unwrap(), code);
        }
    }

    #[test]
    fn six_and_seven_digit_items() {
        let code = LoincCode::from_item(100_000).unwrap();
        assert_eq!(LoincCode::parse(&code.to_string()), Ok(code));
        let max = LoincCode::from_item(MAX_ITEM).unwrap();
        assert_eq!(max.item(), MAX_ITEM);
    }

    #[test]
    fn every_wrong_check_digit_is_rejected() {
        for wrong in 0..=9_u8 {
            let s = format!("8480-{wrong}");
            if wrong == 6 {
                assert!(LoincCode::is_valid(&s));
            } else {
                assert!(!LoincCode::is_valid(&s));
                assert_eq!(
                    LoincCode::parse(&s),
                    Err(CodeError::CheckDigitMismatch {
                        expected: 6,
                        found: wrong
                    })
                );
            }
        }
    }

    #[test]
    fn syntax_errors() {
        assert_eq!(LoincCode::parse(""), Err(CodeError::Empty));
        assert_eq!(LoincCode::parse("84806"), Err(CodeError::MissingHyphen));
        assert_eq!(LoincCode::parse("-6"), Err(CodeError::EmptyItem));
        assert_eq!(LoincCode::parse("08480-6"), Err(CodeError::LeadingZero));
        assert_eq!(
            LoincCode::parse("12345678-1"),
            Err(CodeError::TooLong { digits: 8 })
        );
        assert_eq!(
            LoincCode::parse("84a0-6"),
            Err(CodeError::NotADigit { found: 'a' })
        );
        assert_eq!(
            LoincCode::parse(" 8480-6"),
            Err(CodeError::NotADigit { found: ' ' })
        );
        assert_eq!(
            LoincCode::parse("8480-"),
            Err(CodeError::CheckDigitLength { found: 0 })
        );
        assert_eq!(
            LoincCode::parse("8480-66"),
            Err(CodeError::CheckDigitLength { found: 2 })
        );
        assert_eq!(
            LoincCode::parse("8480-x"),
            Err(CodeError::NotADigit { found: 'x' })
        );
        assert_eq!(
            LoincCode::parse("8480-٦"),
            Err(CodeError::NotADigit { found: '٦' })
        );
    }

    #[test]
    fn item_range() {
        assert_eq!(
            LoincCode::from_item(0),
            Err(CodeError::ItemOutOfRange { item: 0 })
        );
        assert_eq!(
            LoincCode::from_item(MAX_ITEM + 1),
            Err(CodeError::ItemOutOfRange { item: MAX_ITEM + 1 })
        );
    }

    #[test]
    fn orders_numerically() {
        let mut codes: Vec<LoincCode> = ["8480-6", "718-7", "29463-7"]
            .iter()
            .map(|s| s.parse().unwrap())
            .collect();
        codes.sort();
        let sorted: Vec<String> = codes.iter().map(ToString::to_string).collect();
        assert_eq!(sorted, ["718-7", "8480-6", "29463-7"]);
    }

    #[test]
    fn published_exception_is_release_only() {
        // spec/01 rule 7: strict parsing still rejects 11491-6.
        assert!(!LoincCode::is_valid("11491-6"));
        assert_eq!(LoincCode::try_from("8480-6"), LoincCode::parse("8480-6"));
        assert_eq!(
            LoincCode::parse("11491-6"),
            Err(CodeError::CheckDigitMismatch {
                expected: 8,
                found: 6
            })
        );
        let published = LoincCode::parse_published("11491-6").unwrap();
        assert_eq!(published.to_string(), "11491-6");
        assert_eq!(published.check_digit(), 6);
        assert!(!published.has_valid_check_digit());
        assert!(published.is_published_exception());

        // from_item computes the rule 4 digit, a different code.
        let computed = LoincCode::from_item(11_491).unwrap();
        assert_eq!(computed.to_string(), "11491-8");
        assert!(computed.has_valid_check_digit());
        assert!(!computed.is_published_exception());
        assert_ne!(computed, published);
        // spec/01 rule 6: same item, ordered by check digit.
        assert!(published < computed);
        assert_eq!(LoincCode::parse_published("11491-8"), Ok(computed));
    }

    #[test]
    fn every_appendix_c1_code_is_a_release_only_exception() {
        // spec/01 rule 7: LOINC Users' Guide Appendix C.1 lists 14 codes.
        let appendix = [
            "11491-6", "11501-6", "5895-7", "5896-5", "5897-3", "5928-1", "6028-3", "6415-5",
            "6580-7", "6645-7", "6646-5", "6647-3", "6648-1", "6649-9",
        ];
        assert_eq!(PUBLISHED_EXCEPTIONS.len(), appendix.len());
        for s in appendix {
            assert!(
                matches!(
                    LoincCode::parse(s),
                    Err(CodeError::CheckDigitMismatch { .. })
                ),
                "{s} should fail strict parsing"
            );
            let code = LoincCode::parse_published(s).unwrap();
            assert_eq!(code.to_string(), s);
            assert!(code.is_published_exception());
            assert!(!code.has_valid_check_digit());
            // The computed spelling is a different, valid code.
            let computed = LoincCode::from_item(code.item()).unwrap();
            assert_ne!(computed, code);
            assert!(!computed.is_published_exception());
        }
    }

    #[test]
    fn release_parsing_rejects_unlisted_mismatches() {
        for s in ["8480-5", "11491-7"] {
            assert!(matches!(
                LoincCode::parse_published(s),
                Err(CodeError::CheckDigitMismatch { .. })
            ));
        }
        assert_eq!(
            LoincCode::parse_published("011491-6"),
            Err(CodeError::LeadingZero)
        );
    }

    #[test]
    fn errors_display() {
        assert_eq!(
            CodeError::CheckDigitMismatch {
                expected: 6,
                found: 5
            }
            .to_string(),
            "LOINC check digit is 5, expected 6"
        );
        for err in [
            CodeError::Empty,
            CodeError::MissingHyphen,
            CodeError::EmptyItem,
            CodeError::TooLong { digits: 8 },
            CodeError::LeadingZero,
            CodeError::NotADigit { found: 'a' },
            CodeError::CheckDigitLength { found: 2 },
            CodeError::ItemOutOfRange { item: 0 },
            CodeError::UnknownPrefix {
                found: "LX".to_owned(),
            },
        ] {
            assert!(!err.to_string().is_empty());
        }
    }
}
