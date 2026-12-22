//! LOINC® for Rust.
//!
//! LOINC (Logical Observation Identifiers Names and Codes) is the
//! international standard for identifying laboratory tests, clinical
//! observations, and clinical documents. Every LOINC term answers one
//! "question" and is defined by six axes: component, property, time, system,
//! scale, and (optionally) method.
//!
//! This crate implements:
//!
//! - [`LoincCode`]: term codes such as `8480-6`, with the mod-10 check
//!   digit (`spec/01-loinc-code.md`).
//! - [`PrefixedCode`]: part (`LP`), answer (`LA`), answer list (`LL`),
//!   and group (`LG`) codes (`spec/02-prefixed-code.md`).
//! - [`Parts`], [`Axis`], [`Scale`]: the six-axis term model and fully
//!   specified names (`spec/03-parts.md`).
//! - [`LoincTerm`], [`Status`], [`ClassType`]: one row of the LOINC table
//!   (`spec/04-term.md`).
//! - [`csv::CsvReader`] and [`LoincTableReader`]: a streaming reader for the
//!   `Loinc.csv` release file (`spec/05-loinc-table.md`).
//! - [`LoincStore`]: an in-memory, code-ordered term store with lookup,
//!   axis filters, and text search, plus an opt-in [`SearchIndex`] for
//!   repeated searches (`spec/06-store.md`).
//! - [`PartReader`] and [`PartLinkReader`]: streaming readers for the Part
//!   file and its primary term links (`spec/07-part-file.md`).
//! - [`PartIndex`]: the terms that use a Part, by Part code
//!   (`spec/08-part-index.md`).
//! - [`AnswerIndex`], [`AnswerListReader`], [`AnswerListLinkReader`]:
//!   answer lists and their term bindings (`spec/09-answer-file.md`).
//!
//! This crate has no dependencies outside the Rust standard library, and it
//! ships no LOINC content: download the LOINC table from <https://loinc.org>.
//!
//! # Example
//!
//! ```
//! use loinc_core::prelude::*;
//!
//! let code: LoincCode = "8480-6".parse()?; // Systolic blood pressure
//! assert_eq!(code.item(), 8480);
//! assert_eq!(code.check_digit(), 6);
//!
//! // A wrong check digit is rejected.
//! assert!("8480-5".parse::<LoincCode>().is_err());
//!
//! // Compute the check digit for an item number.
//! assert_eq!(LoincCode::from_item(2345)?.to_string(), "2345-7");
//! # Ok::<(), loinc_core::CodeError>(())
//! ```
//!
//! # Trademarks and copyright
//!
//! LOINC® is a registered United States trademark of Regenstrief Institute,
//! Inc. LOINC content is copyright © Regenstrief Institute, Inc. and the
//! Logical Observation Identifiers Names and Codes (LOINC) Committee and is
//! available at no cost under the license at <https://loinc.org/license>.
//! This project is an independent work: it is not affiliated with, endorsed
//! by, or certified by Regenstrief Institute, and it ships no LOINC content.

#![forbid(unsafe_code)]

pub mod answer_file;
pub mod class_type;
pub mod code;
pub mod csv;
pub mod part_file;
pub mod part_index;
pub mod parts;
pub mod prefixed;
mod rows;
pub mod scale;
pub mod status;
pub mod store;
pub mod table;
pub mod term;
pub mod unknown;

pub use answer_file::{
    Answer, AnswerBinding, AnswerIndex, AnswerIndexError, AnswerList, AnswerListKind,
    AnswerListLink, AnswerListLinkReader, AnswerListReader, AnswerListRow,
};
pub use class_type::ClassType;
pub use code::{CodeError, LoincCode};
pub use part_file::{LoincPart, PartLink, PartLinkReader, PartReader};
pub use part_index::{PartIndex, PartIndexError};
pub use parts::{Axis, Parts, PartsError};
pub use prefixed::{CodePrefix, PrefixedCode};
pub use scale::Scale;
pub use status::Status;
pub use store::{LoincStore, SearchIndex};
pub use table::{FieldError, LoincTableReader, TableError};
pub use term::LoincTerm;
pub use unknown::UnknownValue;

/// The types most programs need, for `use loinc_core::prelude::*`.
pub mod prelude {
    pub use crate::{
        Answer, AnswerBinding, AnswerIndex, AnswerIndexError, AnswerList, AnswerListKind,
        AnswerListLink, AnswerListLinkReader, AnswerListReader, AnswerListRow, Axis, ClassType,
        CodeError, CodePrefix, LoincCode, LoincPart, LoincStore, LoincTableReader, LoincTerm,
        PartIndex, PartIndexError, PartLink, PartLinkReader, PartReader, Parts, PrefixedCode,
        Scale, SearchIndex, Status, TableError,
    };
}
