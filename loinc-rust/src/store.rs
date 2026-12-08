//! An in-memory LOINC term store, per spec/06-store.md.

use crate::code::LoincCode;
use crate::parts::Axis;
use crate::table::{LoincTableReader, TableError};
use crate::term::LoincTerm;
use std::collections::BTreeMap;
use std::io::BufRead;

#[derive(Clone, Debug, PartialEq, Eq)]
struct Entry {
    term: LoincTerm,
    /// Lower-cased names, synonyms, and code, for [`LoincStore::search`].
    haystack: String,
}

impl Entry {
    fn new(term: LoincTerm) -> Self {
        let mut haystack = term.code.to_string();
        let names = [
            Some(term.long_common_name.as_str()),
            term.short_name.as_deref(),
            term.display_name.as_deref(),
            term.consumer_name.as_deref(),
            Some(term.parts.component.as_str()),
        ];
        for name in names
            .into_iter()
            .flatten()
            .chain(term.related_names.iter().map(String::as_str))
        {
            haystack.push('\n');
            haystack.push_str(&name.to_lowercase());
        }
        Self { term, haystack }
    }
}

/// LOINC terms keyed by code. Every query returns terms in code order, so
/// results are deterministic (spec/06 rule 1).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct LoincStore {
    entries: BTreeMap<LoincCode, Entry>,
}

impl LoincStore {
    /// An empty store.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            entries: BTreeMap::new(),
        }
    }

    /// Load every term from a `Loinc.csv` reader (spec/06 rule 2).
    ///
    /// # Errors
    ///
    /// The first [`TableError`] the reader yields, or
    /// [`TableError::DuplicateCode`] when two rows share a code.
    pub fn from_reader<R: BufRead>(reader: R) -> Result<Self, TableError> {
        let mut rows = LoincTableReader::new(reader)?;
        let mut store = Self::new();
        while let Some(term) = rows.next() {
            let term = term?;
            let code = term.code;
            if store.insert(term).is_some() {
                return Err(TableError::DuplicateCode {
                    line: rows.line(),
                    code,
                });
            }
        }
        Ok(store)
    }

    /// Add a term, returning the one it replaced, if any.
    pub fn insert(&mut self, term: LoincTerm) -> Option<LoincTerm> {
        self.entries
            .insert(term.code, Entry::new(term))
            .map(|e| e.term)
    }

    /// The term with this code.
    #[must_use]
    pub fn get(&self, code: LoincCode) -> Option<&LoincTerm> {
        self.entries.get(&code).map(|e| &e.term)
    }

    /// The term with this exact code text, e.g. `"8480-6"`; `None` for an
    /// invalid code as well as an absent one. Accepts the published codes
    /// with a non-matching check digit, as the table reader does (spec/06
    /// rule 4).
    #[must_use]
    pub fn get_str(&self, code: &str) -> Option<&LoincTerm> {
        LoincCode::parse_published(code)
            .ok()
            .and_then(|c| self.get(c))
    }

    /// How many terms the store holds.
    #[must_use]
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// Whether the store holds no terms.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// Every term, in code order.
    pub fn iter(&self) -> impl Iterator<Item = &LoincTerm> {
        self.entries.values().map(|e| &e.term)
    }

    /// Terms whose names, synonyms, component, or code contain every
    /// whitespace-separated word of `query`, ignoring case (spec/06 rule 3).
    /// An empty query matches nothing.
    #[must_use]
    pub fn search(&self, query: &str) -> Vec<&LoincTerm> {
        let words: Vec<String> = query.split_whitespace().map(str::to_lowercase).collect();
        if words.is_empty() {
            return Vec::new();
        }
        self.entries
            .values()
            .filter(|e| words.iter().all(|w| e.haystack.contains(w.as_str())))
            .map(|e| &e.term)
            .collect()
    }

    /// Terms whose value on `axis` equals `value`, ignoring ASCII case
    /// (spec/06 rule 5). For [`Axis::Method`], an empty `value` matches
    /// terms with no method.
    #[must_use]
    pub fn with_part(&self, axis: Axis, value: &str) -> Vec<&LoincTerm> {
        self.iter()
            .filter(|t| t.parts.get(axis).unwrap_or("").eq_ignore_ascii_case(value))
            .collect()
    }

    /// Terms in a class, e.g. `"CHEM"`, ignoring ASCII case.
    #[must_use]
    pub fn in_class(&self, class: &str) -> Vec<&LoincTerm> {
        self.iter()
            .filter(|t| t.class.eq_ignore_ascii_case(class))
            .collect()
    }
}

impl FromIterator<LoincTerm> for LoincStore {
    fn from_iter<I: IntoIterator<Item = LoincTerm>>(iter: I) -> Self {
        let mut store = Self::new();
        store.extend(iter);
        store
    }
}

impl Extend<LoincTerm> for LoincStore {
    fn extend<I: IntoIterator<Item = LoincTerm>>(&mut self, iter: I) {
        for term in iter {
            self.insert(term);
        }
    }
}
