//! Fictional LOINC term codes and prefixed codes (spec/10 rules 2-3).
//!
//! Every generated code has an item number in [`FICTIONAL_ITEMS`],
//! `9000000..=9999999`. LOINC term, Part, answer, answer list, and group
//! item numbers are all still at most six digits, so a seven-digit item
//! starting with `9` cannot be mistaken for published content today, and
//! [`is_fictional`] tells generated codes apart at a glance.

use crate::error::RandomError;
use crate::rng::Rng;
use loinc_rust::{CodePrefix, LoincCode, PrefixedCode};
use std::num::NonZeroU64;
use std::ops::RangeInclusive;

/// The first fictional item number.
const FIRST_ITEM: u32 = 9_000_000;

/// The last fictional item number (`loinc_rust::code::MAX_ITEM`).
const LAST_ITEM: u32 = 9_999_999;

/// The item numbers every generated code uses (spec/10 rule 2).
pub const FICTIONAL_ITEMS: RangeInclusive<u32> = FIRST_ITEM..=LAST_ITEM;

/// How many item numbers [`FICTIONAL_ITEMS`] holds: the most distinct
/// codes of one kind a single call can generate (spec/10 rule 3).
pub const MAX_CODES: usize = 1_000_000;

/// Whether an item number is in the fictional range (spec/10 rule 2).
///
/// ```
/// use loinc_random::is_fictional;
/// assert!(is_fictional(9_123_456));
/// assert!(!is_fictional(8_480)); // 8480-6, systolic blood pressure
/// ```
#[must_use]
pub fn is_fictional(item: u32) -> bool {
    FICTIONAL_ITEMS.contains(&item)
}

/// `count` distinct fictional item numbers in ascending order.
///
/// The range is cut into `count` slots of equal width and each item is a
/// random step of `1..=width` past the one before, so items stay distinct,
/// ascending, and inside the range without any retry loop.
pub(crate) fn items(
    rng: &mut Rng,
    count: usize,
    what: &'static str,
) -> Result<Vec<u32>, RandomError> {
    let too_many = RandomError::TooMany {
        what,
        requested: count,
        max: MAX_CODES,
    };
    if count > MAX_CODES {
        return Err(too_many);
    }
    let Some(width) = MAX_CODES
        .checked_div(count)
        .and_then(|w| u64::try_from(w).ok())
        .and_then(NonZeroU64::new)
    else {
        return Ok(Vec::new()); // count == 0
    };
    let mut items = Vec::with_capacity(count);
    // Each step is 1..=width and count * width <= MAX_CODES, so the last
    // item is at most LAST_ITEM; the checks below can only fail if that
    // reasoning were wrong, and then they fail as an error, not a panic.
    let mut previous = u64::from(FIRST_ITEM - 1);
    for _ in 0..count {
        let step = rng.below(width).checked_add(1);
        previous = step
            .and_then(|s| previous.checked_add(s))
            .ok_or_else(|| too_many.clone())?;
        let item = u32::try_from(previous)
            .ok()
            .filter(|&i| i <= LAST_ITEM)
            .ok_or_else(|| too_many.clone())?;
        items.push(item);
    }
    Ok(items)
}

/// `count` distinct fictional LOINC term codes, ascending, with valid
/// check digits (spec/10 rules 2-4).
///
/// ```
/// use loinc_random::{is_fictional, loinc_codes};
///
/// let codes = loinc_codes(7, 3)?;
/// assert_eq!(codes.len(), 3);
/// assert!(codes.windows(2).all(|w| w[0] < w[1]));
/// for code in &codes {
///     assert!(is_fictional(code.item()));
///     assert!(code.has_valid_check_digit());
/// }
/// assert_eq!(codes, loinc_codes(7, 3)?); // same seed, same codes
/// # Ok::<(), loinc_random::RandomError>(())
/// ```
///
/// # Errors
///
/// [`RandomError::TooMany`] when `count` exceeds [`MAX_CODES`].
pub fn loinc_codes(seed: u64, count: usize) -> Result<Vec<LoincCode>, RandomError> {
    term_codes(&mut Rng::new(seed), count)
}

/// `count` distinct fictional prefixed codes (`LP`, `LA`, `LL`, or `LG`),
/// ascending, with valid check digits (spec/10 rules 2-4, spec/02 rule 6).
///
/// ```
/// use loinc_random::prefixed_codes;
/// use loinc_rust::CodePrefix;
///
/// let parts = prefixed_codes(7, CodePrefix::Part, 2)?;
/// assert!(parts.iter().all(|c| c.prefix() == CodePrefix::Part));
/// assert!(parts.iter().all(|c| c.has_valid_check_digit()));
/// assert!(parts[0].to_string().starts_with("LP9"));
/// # Ok::<(), loinc_random::RandomError>(())
/// ```
///
/// # Errors
///
/// [`RandomError::TooMany`] when `count` exceeds [`MAX_CODES`].
pub fn prefixed_codes(
    seed: u64,
    prefix: CodePrefix,
    count: usize,
) -> Result<Vec<PrefixedCode>, RandomError> {
    with_prefix(&mut Rng::new(seed), prefix, count)
}

/// Term codes drawn from an existing generator.
pub(crate) fn term_codes(rng: &mut Rng, count: usize) -> Result<Vec<LoincCode>, RandomError> {
    items(rng, count, "term codes")?
        .into_iter()
        .map(|item| LoincCode::from_item(item).map_err(RandomError::from))
        .collect()
}

/// Prefixed codes drawn from an existing generator.
pub(crate) fn with_prefix(
    rng: &mut Rng,
    prefix: CodePrefix,
    count: usize,
) -> Result<Vec<PrefixedCode>, RandomError> {
    let what = match prefix {
        CodePrefix::Part => "LP codes",
        CodePrefix::Answer => "LA codes",
        CodePrefix::AnswerList => "LL codes",
        CodePrefix::Group => "LG codes",
    };
    items(rng, count, what)?
        .into_iter()
        .map(|item| PrefixedCode::from_item(prefix, item).map_err(RandomError::from))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn items_are_distinct_ascending_and_fictional() {
        for count in [0, 1, 2, 7, 1_000, 99_999] {
            let items = items(&mut Rng::new(11), count, "test").unwrap();
            assert_eq!(items.len(), count);
            assert!(items.windows(2).all(|w| w[0] < w[1]));
            assert!(items.iter().all(|&i| is_fictional(i)));
        }
    }

    #[test]
    fn the_whole_range_can_be_used_and_no_more() {
        let all = items(&mut Rng::new(3), MAX_CODES, "test").unwrap();
        assert_eq!(all.first(), Some(&FIRST_ITEM));
        assert_eq!(all.last(), Some(&LAST_ITEM));
        assert_eq!(
            items(&mut Rng::new(3), MAX_CODES + 1, "test"),
            Err(RandomError::TooMany {
                what: "test",
                requested: MAX_CODES + 1,
                max: MAX_CODES
            })
        );
    }

    #[test]
    fn codes_round_trip_through_the_parsers() {
        for code in loinc_codes(1, 50).unwrap() {
            assert_eq!(LoincCode::parse(&code.to_string()), Ok(code));
            assert!(!code.is_published_exception());
        }
        for prefix in CodePrefix::ALL {
            for code in prefixed_codes(1, prefix, 50).unwrap() {
                assert_eq!(code.prefix(), prefix);
                assert!(code.has_valid_check_digit());
                assert_eq!(PrefixedCode::parse(&code.to_string()), Ok(code));
            }
        }
        assert!(matches!(
            prefixed_codes(1, CodePrefix::Group, MAX_CODES + 1),
            Err(RandomError::TooMany {
                what: "LG codes",
                ..
            })
        ));
    }

    #[test]
    fn range_bounds() {
        assert!(is_fictional(FIRST_ITEM) && is_fictional(LAST_ITEM));
        assert!(!is_fictional(FIRST_ITEM - 1));
        assert_eq!(LAST_ITEM, loinc_rust::code::MAX_ITEM);
        assert_eq!(
            usize::try_from(LAST_ITEM - FIRST_ITEM + 1).unwrap(),
            MAX_CODES
        );
    }
}
