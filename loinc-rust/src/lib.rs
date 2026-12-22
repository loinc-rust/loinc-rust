//! LOINC® for Rust in one dependency (spec/12).
//!
//! This crate has no logic of its own. It re-exports the workspace's crates:
//!
//! | Path | Crate | Feature |
//! |---|---|---|
//! | `loinc_rust::*` | `loinc-core`: codes, terms, readers, the store | always |
//! | `loinc_rust::fake` | `loinc-fake`: fictional data | `fake` |
//! | `loinc_rust::cli` | `loinc-cli`: the command line as a library | `cli` (turns on `fake`) |
//!
//! `full` turns on every feature. With no features there are no external
//! dependencies; `cli` adds clap.
//!
//! The feature `cli` gives the library entry point only. To install the
//! `loinc` binary, install `loinc-cli`.
//!
//! # Example
//!
//! ```
//! use loinc_rust::prelude::*;
//!
//! let code: LoincCode = "8480-6".parse()?;
//! assert_eq!(code.item(), 8480);
//! # Ok::<(), loinc_rust::CodeError>(())
//! ```
//!
//! LOINC® is a registered United States trademark of Regenstrief Institute,
//! Inc. This project is independent of Regenstrief Institute and ships no
//! LOINC content.

#![forbid(unsafe_code)]

pub use loinc_core::*;

#[cfg(feature = "cli")]
pub use loinc_cli as cli;
#[cfg(feature = "fake")]
pub use loinc_fake as fake;
