//! Seeded, deterministic, entirely fictional LOINC®-shaped data (spec/10).
//!
//! LOINC content comes with its own license and this workspace never ships
//! any (CLAUDE.md rule 5). Tests, demos, benchmarks, tutorials, and anyone
//! without a LOINC account still need something realistic to run on. This
//! crate makes it: [`generate`] builds a **seeded, deterministic, fictional**
//! release, with terms, Parts, answer lists, and the links between them.
//! [`RandomRelease::write_release`] writes it as a directory laid out like
//! a LOINC download, which every `loinc-rust` reader loads exactly as it
//! would the real thing.
//!
//! # Quick start
//!
//! ```
//! use loinc_random::{generate, RandomOptions};
//!
//! let release = generate(&RandomOptions::new().with_terms(200).with_seed(7))?;
//!
//! // Straight into the loinc-rust types, with no files at all.
//! let store = release.store();
//! assert_eq!(store.len(), 200);
//! for term in store.search("glucose").into_iter().take(3) {
//!     println!("{}\t{}", term.code, term.long_common_name);
//! }
//! # Ok::<(), loinc_random::RandomError>(())
//! ```
//!
//! Or from the `loinc` binary in the `loinc-cli` crate:
//!
//! ```sh
//! loinc random release ./fake-release --terms 5000 --seed 42
//! loinc search ./fake-release glucose serum
//! loinc random codes --count 3 --prefix LP
//! ```
//!
//! # What you can generate
//!
//! | Function | Output |
//! |---|---|
//! | [`loinc_codes`] | distinct term codes such as `9000017-3` |
//! | [`prefixed_codes`] | distinct `LP`, `LA`, `LL`, or `LG` codes |
//! | [`generate`] | a [`RandomRelease`]: terms, Parts, answer lists, links |
//! | [`RandomRelease::loinc_table_csv`] and friends | each release file as CSV text |
//! | [`RandomRelease::write_release`] | a whole release directory ([`RELEASE_FILES`]) |
//! | [`RandomRelease::store`], [`RandomRelease::part_index`], [`RandomRelease::answer_index`] | `loinc-rust` values |
//!
//! [`Rng`], the generator underneath, is public too, for callers that want
//! their own fictional values from the same seed discipline.
//!
//! # What a term looks like
//!
//! Terms are drawn from a small vocabulary of generic laboratory and
//! clinical language (chemistry, enzymes, 24-hour urine, hematology counts,
//! urinalysis strips, microbiology, serology, vital signs, clinical notes,
//! and survey questions). Each term's parts fit together: a `PrThr` property
//! goes with the `Ord` scale, `MRat` with `24H`, units match the property.
//! Its names follow LOINC's patterns:
//!
//! | Field | Example |
//! |---|---|
//! | `LOINC_NUM` | `9004113-1` |
//! | Fully specified name | `Glucose:MCnc:Pt:Ser/Plas:Qn` |
//! | `LONG_COMMON_NAME` | `Glucose [Mass/volume] in Serum or Plasma` |
//! | `SHORTNAME` | `Glucose SerPl-mCnc` |
//! | `RELATEDNAMES2` | `Synthetic; Mass/volume; Serum or Plasma` |
//!
//! # Guarantees
//!
//! spec/10 is the normative statement. In short:
//!
//! 1. **Deterministic.** The same [`RandomOptions`] give the same output, on
//!    every platform and in every release of this crate; a change to the
//!    sequence is a changelogged, breaking decision.
//! 2. **Recognisably fictional.** Every item number is in
//!    [`FICTIONAL_ITEMS`] (`9000000..=9999999`, never assigned by LOINC),
//!    every term carries the synonym `Synthetic`, and a written release
//!    includes a `README.txt` that says so.
//! 3. **Never panics.** Asking for more than [`MAX_CODES`] of anything is
//!    a [`RandomError`].
//! 4. **Valid.** Codes have correct check digits, codes are distinct and
//!    ascending, and every file reads back through the `loinc-rust`
//!    readers without error.
//!
//! # Not for
//!
//! Generated data is shaped like LOINC but means nothing clinically. Never
//! use it for patient care, for mapping, or as a stand-in for the real
//! LOINC table in production. [`Rng`] is not cryptographically secure.
//!
//! # Trademarks
//!
//! LOINC® is a registered United States trademark of Regenstrief Institute,
//! Inc. This project is an independent work: it is not affiliated with,
//! endorsed by, or certified by Regenstrief Institute, and it ships no LOINC
//! content.

#![forbid(unsafe_code)]

mod codes;
mod error;
mod generate;
mod release;
mod rng;
mod vocabulary;

pub use codes::{FICTIONAL_ITEMS, MAX_CODES, is_fictional, loinc_codes, prefixed_codes};
pub use error::RandomError;
pub use generate::{
    RandomAnswer, RandomAnswerLink, RandomAnswerList, RandomOptions, RandomPart, RandomPartLink,
    RandomRelease, generate,
};
pub use release::{
    ANSWER_LINK_PATH, ANSWER_LIST_PATH, LOINC_TABLE_PATH, PART_LINK_PATH, PART_PATH, README_PATH,
    RELEASE_FILES,
};
pub use rng::Rng;
