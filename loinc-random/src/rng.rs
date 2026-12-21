//! The generator's only source of randomness (spec/10 rule 1).

use std::num::NonZeroU64;

/// The state an all-zero seed is replaced with: xorshift has a fixed point
/// at zero, so a zero state would emit zeros forever. This is the 64-bit
/// golden-ratio constant, a conventional nothing-up-my-sleeve seed.
const ZERO_SEED_STATE: u64 = 0x9E37_79B9_7F4A_7C15;

/// The xorshift64* multiplier (Vigna, "An experimental exploration of
/// Marsaglia's xorshift generators, scrambled", 2016).
const MULTIPLIER: u64 = 0x2545_F491_4F6C_DD1D;

/// `100` as a [`NonZeroU64`], for percentage rolls.
const HUNDRED: NonZeroU64 = match NonZeroU64::new(100) {
    Some(hundred) => hundred,
    None => NonZeroU64::MAX,
};

/// A seeded xorshift64* pseudo-random number generator.
///
/// Synthetic data needs determinism, not statistical or cryptographic
/// quality (spec/10 rule 1): the same seed yields the same sequence on every
/// platform, in every process, in every release of this crate. It must not
/// be used for anything security-sensitive.
///
/// ```
/// use loinc_random::Rng;
/// use std::num::NonZeroU64;
///
/// let mut rng = Rng::new(42);
/// let six = NonZeroU64::new(6).ok_or("six is not zero")?;
/// let roll = rng.below(six).checked_add(1).ok_or("overflow")?; // a die roll, 1..=6
/// assert!((1..=6).contains(&roll));
///
/// // Same seed, same sequence: in this process and every other.
/// assert_eq!(Rng::new(42).next_u64(), Rng::new(42).next_u64());
/// # Ok::<(), &'static str>(())
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Rng {
    state: u64,
}

impl Rng {
    /// A generator seeded with `seed`. Every seed, zero included, is
    /// valid, and distinct nonzero seeds start distinct sequences.
    #[must_use]
    pub fn new(seed: u64) -> Self {
        let state = NonZeroU64::new(seed).map_or(ZERO_SEED_STATE, NonZeroU64::get);
        Self { state }
    }

    /// The next 64 pseudo-random bits.
    ///
    /// The `wrapping_*` calls are the algorithm, not an overflow escape:
    /// xorshift shifts bits out on purpose and xorshift64* multiplies
    /// modulo 2^64 by definition.
    pub fn next_u64(&mut self) -> u64 {
        let mut x = self.state;
        x ^= x.wrapping_shr(12);
        x ^= x.wrapping_shl(25);
        x ^= x.wrapping_shr(27);
        self.state = x;
        // xorshift64* scrambles the state by multiplying modulo 2^64.
        x.wrapping_mul(MULTIPLIER)
    }

    /// A value in `0..bound`. Taking the bound as [`NonZeroU64`] makes an
    /// empty range unrepresentable rather than a runtime error. The modulo
    /// bias is below `bound / 2^64`, negligible for the bounds used here.
    pub fn below(&mut self, bound: NonZeroU64) -> u64 {
        self.next_u64().checked_rem(bound.get()).unwrap_or(0)
    }

    /// An index in `0..len`, or `None` when `len` is zero.
    ///
    /// ```
    /// use loinc_random::Rng;
    ///
    /// let mut rng = Rng::new(5);
    /// assert_eq!(rng.index(0), None);
    /// assert!(rng.index(3).is_some_and(|i| i < 3));
    /// ```
    pub fn index(&mut self, len: usize) -> Option<usize> {
        let bound = NonZeroU64::new(u64::try_from(len).ok()?)?;
        usize::try_from(self.below(bound)).ok()
    }

    /// True with probability `percent`/100: `0` is never, `100` or more is
    /// always.
    ///
    /// ```
    /// use loinc_random::Rng;
    ///
    /// let mut rng = Rng::new(3);
    /// assert!(!rng.chance(0));
    /// assert!(rng.chance(100));
    /// ```
    pub fn chance(&mut self, percent: u8) -> bool {
        self.below(HUNDRED) < u64::from(percent)
    }

    /// A uniformly chosen element of `items`, or `None` when it is empty.
    ///
    /// ```
    /// use loinc_random::Rng;
    ///
    /// let mut rng = Rng::new(1);
    /// assert_eq!(rng.pick::<u8>(&[]), None);
    /// assert!(matches!(rng.pick(&["Bld", "Urine"]), Some(&("Bld" | "Urine"))));
    /// ```
    pub fn pick<'a, T>(&mut self, items: &'a [T]) -> Option<&'a T> {
        self.index(items.len()).and_then(|i| items.get(i))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn same_seed_same_sequence_and_different_seeds_differ() {
        let mut a = Rng::new(42);
        let mut b = Rng::new(42);
        let mut c = Rng::new(43);
        let first: Vec<u64> = (0..8).map(|_| a.next_u64()).collect();
        let second: Vec<u64> = (0..8).map(|_| b.next_u64()).collect();
        let third: Vec<u64> = (0..8).map(|_| c.next_u64()).collect();
        assert_eq!(first, second);
        assert_ne!(first, third);
    }

    #[test]
    fn known_sequence_is_stable_across_releases() {
        // spec/10 rule 1: a changed sequence changes every generated data
        // set, so it must be a deliberate, changelogged decision.
        let mut rng = Rng::new(1);
        assert_eq!(rng.next_u64(), 5_180_492_295_206_395_165);
        assert_eq!(rng.next_u64(), 12_380_297_144_915_551_517);
    }

    #[test]
    fn zero_seed_does_not_stick_at_zero() {
        let mut rng = Rng::new(0);
        assert_ne!(rng.next_u64(), 0);
        assert_eq!(Rng::new(0), Rng::new(ZERO_SEED_STATE));
    }

    #[test]
    fn below_index_chance_and_pick_stay_in_range() {
        let mut rng = Rng::new(7);
        let five = NonZeroU64::new(5).unwrap();
        assert!((0..1000).all(|_| rng.below(five) < 5));
        assert!((0..1000).all(|_| rng.index(5).is_some_and(|i| i < 5)));
        assert_eq!(rng.index(0), None);
        assert!((0..1000).all(|_| !rng.chance(0)));
        assert!((0..1000).all(|_| rng.chance(100)));
        assert!((0..1000).all(|_| rng.chance(255)));
        let some = (0..1000).filter(|_| rng.chance(50)).count();
        assert!((300..700).contains(&some), "{some}");
        assert_eq!(rng.pick::<u8>(&[]), None);
        assert_eq!(rng.pick(&[9]), Some(&9));
        let mut seen = [false; 3];
        for _ in 0..100 {
            let i = rng.index(3).unwrap();
            seen[i] = true;
        }
        assert_eq!(seen, [true; 3], "every index is reachable");
    }
}
