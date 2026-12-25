//! An in-memory LOINC term store, per spec/06-store.md.

use crate::code::LoincCode;
use crate::parts::Axis;
use crate::table::{LoincTableReader, TableError};
use crate::term::LoincTerm;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::io::BufRead;

#[derive(Clone, Debug, PartialEq, Eq)]
struct Entry {
    term: LoincTerm,
    /// Lower-cased names, synonyms, and code, for [`LoincStore::search`].
    haystack: String,
}

/// Lower-case `text` for search. A final sigma becomes a plain one, so that
/// a match does not depend on where in a word the letter stood (spec/06
/// rule 3).
fn fold_case(text: &str) -> String {
    if text.is_ascii() {
        text.to_ascii_lowercase()
    } else {
        text.to_lowercase().replace('ς', "σ")
    }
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
            haystack.push_str(&fold_case(name));
        }
        Self { term, haystack }
    }
}

struct Query {
    words: Vec<String>,
}

impl Query {
    fn new(query: &str) -> Self {
        Self {
            words: query.split_whitespace().map(fold_case).collect(),
        }
    }

    fn matches(&self, entry: &Entry) -> bool {
        !self.words.is_empty()
            && self
                .words
                .iter()
                .all(|word| entry.haystack.contains(word.as_str()))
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
        Self::from_reader_filtered(reader, |_| true)
    }

    /// Load only the terms `keep` returns true for (spec/06 rule 7). Every
    /// row is still checked, so the errors are those of
    /// [`Self::from_reader`], but far less memory is used when few terms are
    /// kept.
    ///
    /// ```
    /// use loinc_core::LoincStore;
    ///
    /// let table = "LOINC_NUM,COMPONENT,PROPERTY,TIME_ASPCT,SYSTEM,SCALE_TYP,\
    ///              METHOD_TYP,CLASS,CLASSTYPE,STATUS,LONG_COMMON_NAME\n\
    ///              1-8,A,Prid,Pt,XXX,Nom,,CHEM,1,ACTIVE,Placeholder A\n\
    ///              2-6,B,Prid,Pt,XXX,Nom,,MICRO,1,ACTIVE,Placeholder B\n";
    /// let store = LoincStore::from_reader_filtered(table.as_bytes(), |t| t.class == "MICRO")?;
    /// assert_eq!(store.len(), 1);
    /// # Ok::<(), loinc_core::TableError>(())
    /// ```
    ///
    /// # Errors
    ///
    /// As for [`Self::from_reader`], for rows not kept as well.
    pub fn from_reader_filtered<R: BufRead>(
        reader: R,
        keep: impl FnMut(&LoincTerm) -> bool,
    ) -> Result<Self, TableError> {
        Self::from_reader_filtered_limit(reader, 0, keep)
    }

    /// Like [`Self::from_reader_filtered`], retaining the lowest `limit`
    /// matching codes (zero for all). Checks every row (spec/06 rule 7).
    /// The predicate may be skipped for codes already outside the limit.
    ///
    /// # Errors
    ///
    /// The first row error or duplicate, even beyond the limit.
    pub fn from_reader_filtered_limit<R: BufRead>(
        reader: R,
        limit: usize,
        mut keep: impl FnMut(&LoincTerm) -> bool,
    ) -> Result<Self, TableError> {
        Self::read_selected(reader, limit, |term| keep(&term).then(|| Entry::new(term)))
    }

    /// Load the first `limit` matches of [`Self::search`] in code order,
    /// or all matches for zero (spec/06 rules 3 and 7).
    ///
    /// # Errors
    ///
    /// The first row error or duplicate, even beyond the limit.
    pub fn from_reader_search<R: BufRead>(
        reader: R,
        query: &str,
        limit: usize,
    ) -> Result<Self, TableError> {
        let query = Query::new(query);
        Self::read_selected(reader, limit, |term| {
            let entry = Entry::new(term);
            query.matches(&entry).then_some(entry)
        })
    }

    fn read_selected<R: BufRead>(
        reader: R,
        limit: usize,
        mut select: impl FnMut(LoincTerm) -> Option<Entry>,
    ) -> Result<Self, TableError> {
        let mut rows = LoincTableReader::new(reader)?;
        let mut store = Self::new();
        // Only codes are needed for discarded terms, including evictions.
        let mut others = BTreeSet::new();
        while let Some(term) = rows.next() {
            let term = term?;
            let code = term.code;
            // A larger code cannot enter the result once the limit is
            // reached. Still parse it and check it for duplicates.
            let beyond_limit = limit != 0
                && store.len() == limit
                && store
                    .entries
                    .last_key_value()
                    .is_some_and(|(last, _)| code > *last);
            let duplicate = if !beyond_limit && let Some(entry) = select(term) {
                store.entries.insert(code, entry).is_some() || others.contains(&code)
            } else {
                !others.insert(code) || store.get(code).is_some()
            };
            if duplicate {
                return Err(TableError::DuplicateCode {
                    line: rows.line(),
                    code,
                });
            }
            if limit != 0
                && store.len() > limit
                && let Some((largest, _)) = store.entries.pop_last()
            {
                others.insert(largest);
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

    /// Build a [`SearchIndex`] for faster repeated searches (spec/06 rule 6).
    #[must_use]
    pub fn search_index(&self) -> SearchIndex<'_> {
        SearchIndex::new(self)
    }

    /// Terms whose names, synonyms, component, or code contain every
    /// whitespace-separated word of `query`, ignoring case (spec/06 rule 3).
    /// An empty query matches nothing.
    #[must_use]
    pub fn search(&self, query: &str) -> Vec<&LoincTerm> {
        let query = Query::new(query);
        if query.words.is_empty() {
            return Vec::new();
        }
        self.entries
            .values()
            .filter(|e| query.matches(e))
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

/// The distinct three-byte windows of `text`, sorted.
fn trigrams(text: &str) -> Vec<[u8; 3]> {
    let mut grams: Vec<[u8; 3]> = text.as_bytes().array_windows::<3>().copied().collect();
    grams.sort_unstable();
    grams.dedup();
    grams
}

/// A read-only search index over a [`LoincStore`] (spec/06 rule 6).
///
/// It finds the terms whose text holds every three-byte window of each
/// query word, then checks each with the same test as
/// [`LoincStore::search`], so it returns exactly the same terms in the same
/// order, only sooner. It borrows the store, so the store cannot change
/// while the index exists.
#[derive(Clone, Debug)]
pub struct SearchIndex<'a> {
    /// Entries in code order; a posting is an index into this.
    entries: Vec<&'a Entry>,
    /// For each three-byte window, the entries whose text holds it, ascending.
    postings: HashMap<[u8; 3], Vec<u32>>,
    /// False when the store has more terms than a `u32` can number; then
    /// every search falls back to a full scan.
    complete: bool,
}

impl<'a> SearchIndex<'a> {
    fn new(store: &'a LoincStore) -> Self {
        let entries: Vec<&Entry> = store.entries.values().collect();
        let mut postings: HashMap<[u8; 3], Vec<u32>> = HashMap::new();
        let mut complete = true;
        for (position, entry) in entries.iter().enumerate() {
            let Ok(id) = u32::try_from(position) else {
                complete = false;
                break;
            };
            for gram in trigrams(&entry.haystack) {
                postings.entry(gram).or_default().push(id);
            }
        }
        if !complete {
            postings.clear();
        }
        Self {
            entries,
            postings,
            complete,
        }
    }

    /// The same terms as [`LoincStore::search`] for `query`, in the same
    /// (code) order (spec/06 rules 3 and 6).
    #[must_use]
    pub fn search(&self, query: &str) -> Vec<&'a LoincTerm> {
        let query = Query::new(query);
        if query.words.is_empty() {
            return Vec::new();
        }
        let grams: Vec<[u8; 3]> = query.words.iter().flat_map(|w| trigrams(w)).collect();
        if !self.complete || grams.is_empty() {
            // Every word is shorter than three bytes, or the index is
            // incomplete: scan, as the store does.
            return self
                .entries
                .iter()
                .filter(|e| query.matches(e))
                .map(|e| &e.term)
                .collect();
        }
        let mut lists: Vec<&Vec<u32>> = Vec::new();
        for gram in &grams {
            match self.postings.get(gram) {
                Some(list) => lists.push(list),
                // A window no term holds: nothing can match.
                None => return Vec::new(),
            }
        }
        lists.sort_by_key(|list| list.len());
        let Some((shortest, rest)) = lists.split_first() else {
            return Vec::new();
        };
        shortest
            .iter()
            .filter(|id| rest.iter().all(|list| list.binary_search(id).is_ok()))
            .filter_map(|&id| usize::try_from(id).ok().and_then(|i| self.entries.get(i)))
            .filter(|e| query.matches(e))
            .map(|e| &e.term)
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{ClassType, Parts, Scale, Status};

    #[test]
    fn trigrams_are_sorted_and_unique() {
        assert!(trigrams("").is_empty());
        assert!(trigrams("ab").is_empty());
        assert_eq!(trigrams("abcaab"), [*b"aab", *b"abc", *b"bca", *b"caa"]);
    }

    #[test]
    fn index_uses_postings_when_complete_and_scans_otherwise() {
        let mut store = LoincStore::new();
        store.insert(LoincTerm {
            code: "2345-7".parse().unwrap(),
            parts: Parts {
                component: "Glucose".to_owned(),
                property: "MCnc".to_owned(),
                time: "Pt".to_owned(),
                system: "Ser/Plas".to_owned(),
                scale: Scale::Quantitative,
                method: None,
            },
            class: "CHEM".to_owned(),
            class_type: ClassType::Laboratory,
            status: Status::Active,
            long_common_name: "Glucose [Mass/volume] in Serum or Plasma".to_owned(),
            short_name: None,
            display_name: None,
            consumer_name: None,
            example_ucum_units: None,
            order_obs: None,
            related_names: Vec::new(),
        });
        let mut index = store.search_index();
        // Clearing postings proves `>= 3`-byte queries use `postings` when `complete`.
        index.postings.clear();
        assert!(index.search("glucose").is_empty());
        // Short queries (`< 3` bytes) fall back to scanning.
        assert_eq!(index.search("gl").len(), 1);
        // Incomplete indexes also fall back to scanning.
        index.complete = false;
        assert_eq!(index.search("glucose").len(), 1);
    }
}
