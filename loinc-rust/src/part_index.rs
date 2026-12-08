//! An index from LOINC Parts to the terms that use them, per
//! spec/08-part-index.md.

use crate::code::LoincCode;
use crate::part_file::{LoincPart, PartLinkReader, PartReader};
use crate::prefixed::PrefixedCode;
use crate::store::LoincStore;
use crate::table::TableError;
use crate::term::LoincTerm;
use std::collections::{BTreeMap, BTreeSet};
use std::error::Error;
use std::fmt;
use std::io::BufRead;

/// Why a [`PartIndex`] could not be built (spec/08 rule 2).
#[derive(Debug)]
#[non_exhaustive]
pub enum PartIndexError {
    /// An error reading the Part file (`Part.csv`).
    Parts(TableError),
    /// An error reading the primary link file (`LoincPartLink_Primary.csv`).
    Links(TableError),
    /// A Part code appears twice in the Part file.
    DuplicatePart {
        /// The second row's starting line in the Part file.
        line: usize,
        /// The repeated Part code.
        code: PrefixedCode,
    },
    /// A link names a Part that is not in the Part file.
    UnknownPart {
        /// The link's starting line in the link file.
        line: usize,
        /// The Part code the link names.
        code: PrefixedCode,
    },
}

impl fmt::Display for PartIndexError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Parts(e) => write!(f, "Part file: {e}"),
            Self::Links(e) => write!(f, "Part link file: {e}"),
            Self::DuplicatePart { line, code } => {
                write!(f, "Part file: line {line}: duplicate Part {code}")
            }
            Self::UnknownPart { line, code } => {
                write!(
                    f,
                    "Part link file: line {line}: Part {code} is not in the Part file"
                )
            }
        }
    }
}

impl Error for PartIndexError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Parts(e) | Self::Links(e) => Some(e),
            _ => None,
        }
    }
}

/// Parts by code, and the terms linked to each (spec/08).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PartIndex {
    parts: BTreeMap<PrefixedCode, LoincPart>,
    terms_by_part: BTreeMap<PrefixedCode, BTreeSet<LoincCode>>,
    parts_by_term: BTreeMap<LoincCode, BTreeSet<PrefixedCode>>,
}

impl PartIndex {
    /// Build an index from a Part file and a primary link file
    /// (spec/08 rules 1-3).
    ///
    /// # Errors
    ///
    /// The first row error in either file, a Part code repeated in the Part
    /// file, or a link to a Part that is not in the Part file; see
    /// [`PartIndexError`].
    pub fn from_readers<P: BufRead, L: BufRead>(
        parts: P,
        links: L,
    ) -> Result<Self, PartIndexError> {
        let mut index = Self::default();
        let mut part_rows = PartReader::new(parts).map_err(PartIndexError::Parts)?;
        while let Some(part) = part_rows.next() {
            let part = part.map_err(PartIndexError::Parts)?;
            let code = part.code;
            if index.parts.insert(code, part).is_some() {
                return Err(PartIndexError::DuplicatePart {
                    line: part_rows.line(),
                    code,
                });
            }
        }
        let mut link_rows = PartLinkReader::new(links).map_err(PartIndexError::Links)?;
        while let Some(link) = link_rows.next() {
            let link = link.map_err(PartIndexError::Links)?;
            if !index.parts.contains_key(&link.part) {
                return Err(PartIndexError::UnknownPart {
                    line: link_rows.line(),
                    code: link.part,
                });
            }
            // Sets make a repeated link count once (spec/08 rule 3).
            index
                .terms_by_part
                .entry(link.part)
                .or_default()
                .insert(link.term);
            index
                .parts_by_term
                .entry(link.term)
                .or_default()
                .insert(link.part);
        }
        Ok(index)
    }

    /// The Part with this code.
    #[must_use]
    pub fn part(&self, code: PrefixedCode) -> Option<&LoincPart> {
        self.parts.get(&code)
    }

    /// The Part with this code text, e.g. `"LP14635-4"`; `None` for an
    /// invalid code as well as an absent one.
    #[must_use]
    pub fn part_str(&self, code: &str) -> Option<&LoincPart> {
        PrefixedCode::parse(code).ok().and_then(|c| self.part(c))
    }

    /// How many Parts the index holds.
    #[must_use]
    pub fn len(&self) -> usize {
        self.parts.len()
    }

    /// Whether the index holds no Parts.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.parts.is_empty()
    }

    /// Every Part, in Part code order.
    pub fn parts(&self) -> impl Iterator<Item = &LoincPart> {
        self.parts.values()
    }

    /// The codes of the terms linked to a Part: unique, in code order
    /// (spec/08 rule 5). Empty for a Part with no links or no such Part.
    #[must_use]
    pub fn term_codes(&self, part: PrefixedCode) -> Vec<LoincCode> {
        self.terms_by_part
            .get(&part)
            .into_iter()
            .flatten()
            .copied()
            .collect()
    }

    /// The Parts linked to a term: unique, in Part code order (spec/08 rule 5).
    #[must_use]
    pub fn parts_of(&self, term: LoincCode) -> Vec<&LoincPart> {
        self.parts_by_term
            .get(&term)
            .into_iter()
            .flatten()
            .filter_map(|code| self.parts.get(code))
            .collect()
    }

    /// The terms in `store` linked to a Part, in code order. Linked terms
    /// the store does not hold are skipped (spec/08 rule 4).
    #[must_use]
    pub fn terms<'a>(&self, store: &'a LoincStore, part: PrefixedCode) -> Vec<&'a LoincTerm> {
        self.terms_by_part
            .get(&part)
            .into_iter()
            .flatten()
            .filter_map(|&code| store.get(code))
            .collect()
    }
}
