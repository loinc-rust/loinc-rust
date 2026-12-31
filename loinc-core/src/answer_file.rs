//! Readers for LOINC answer lists (`AnswerList.csv`) and their term
//! bindings (`LoincAnswerListLink.csv`), and an index over both, per
//! spec/09-answer-file.md.

use crate::code::LoincCode;
use crate::prefixed::{CodePrefix, PrefixedCode};
use crate::rows::Rows;
use crate::table::{FieldError, TableError};
use crate::unknown::UnknownValue;
use std::collections::BTreeMap;
use std::error::Error;
use std::fmt;
use std::io::BufRead;

/// One row of `AnswerList.csv` (spec/09 rules 2-4).
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct AnswerListRow {
    /// The list's `LL` code (`AnswerListId`).
    pub list: PrefixedCode,
    /// The list's name (`AnswerListName`).
    pub list_name: String,
    /// The list's OID (`AnswerListOID`), when present.
    pub oid: Option<String>,
    /// Whether the list is defined outside LOINC (`ExtDefinedYN` is `Y`).
    pub external: bool,
    /// An external list's code system (`ExtDefinedAnswerListCodeSystem`).
    pub external_code_system: Option<String>,
    /// An external list's link (`ExtDefinedAnswerListLink`).
    pub external_link: Option<String>,
    /// The answer's `LA` code (`AnswerStringId`), when present.
    pub answer: Option<PrefixedCode>,
    /// The answer's local code (`LocalAnswerCode`), when present.
    pub local_code: Option<String>,
    /// The answer's position in the list (`SequenceNumber`), when present.
    pub sequence: Option<u32>,
    /// The answer's text (`DisplayText`), when present.
    pub display_text: Option<String>,
    /// The answer's score (`Score`), as published, when present.
    pub score: Option<String>,
}

/// One row of `LoincAnswerListLink.csv` (spec/09 rule 5).
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct AnswerListLink {
    /// The term (`LoincNumber`).
    pub term: LoincCode,
    /// The list's `LL` code (`AnswerListId`).
    pub list: PrefixedCode,
    /// The link type (`AnswerListLinkType`), such as `NORMATIVE` or `EXAMPLE`.
    pub link_type: String,
    /// Where the binding applies (`ApplicableContext`), such as a panel; `None` for everywhere.
    pub context: Option<String>,
    /// The term's long common name (`LongCommonName`), when present.
    pub term_name: Option<String>,
    /// The list's name (`AnswerListName`), when present.
    pub list_name: Option<String>,
}

/// Columns `AnswerList.csv` must have (spec/09 rule 2).
pub const ANSWER_LIST_REQUIRED_COLUMNS: [&str; 3] =
    ["AnswerListId", "AnswerListName", "ExtDefinedYN"];

/// Columns read from `AnswerList.csv` when present (spec/09 rule 2).
pub const ANSWER_LIST_OPTIONAL_COLUMNS: [&str; 8] = [
    "AnswerListOID",
    "ExtDefinedAnswerListCodeSystem",
    "ExtDefinedAnswerListLink",
    "AnswerStringId",
    "LocalAnswerCode",
    "SequenceNumber",
    "DisplayText",
    "Score",
];

/// Columns `LoincAnswerListLink.csv` must have (spec/09 rule 5).
pub const ANSWER_LINK_REQUIRED_COLUMNS: [&str; 3] =
    ["LoincNumber", "AnswerListId", "AnswerListLinkType"];

/// Columns read from `LoincAnswerListLink.csv` when present (spec/09 rule 5).
pub const ANSWER_LINK_OPTIONAL_COLUMNS: [&str; 3] =
    ["ApplicableContext", "LongCommonName", "AnswerListName"];

/// Streams [`AnswerListRow`]s from `AnswerList.csv` (spec/09).
#[derive(Debug)]
pub struct AnswerListReader<R> {
    rows: Rows<R>,
}

impl<R: BufRead> AnswerListReader<R> {
    /// Read the header row and prepare to read list rows.
    ///
    /// # Errors
    ///
    /// [`TableError::MissingHeader`] for empty input,
    /// [`TableError::MissingColumn`] for a header without a required
    /// column, [`TableError::DuplicateColumn`] for one that repeats a column
    /// this reader uses, or a CSV error in the header itself.
    pub fn new(reader: R) -> Result<Self, TableError> {
        Ok(Self {
            rows: Rows::new(
                reader,
                &ANSWER_LIST_REQUIRED_COLUMNS,
                &ANSWER_LIST_OPTIONAL_COLUMNS,
            )?,
        })
    }

    /// The line on which the most recently read row started.
    #[must_use]
    pub const fn line(&self) -> usize {
        self.rows.line()
    }

    /// The line on which the most recently read row ended (spec/05 rule 9).
    #[must_use]
    pub const fn last_line(&self) -> usize {
        self.rows.last_line()
    }
}

impl<R: BufRead> Iterator for AnswerListReader<R> {
    type Item = Result<AnswerListRow, TableError>;

    fn next(&mut self) -> Option<Self::Item> {
        let record = match self.rows.next_record()? {
            Ok(record) => record,
            Err(e) => return Some(Err(e)),
        };
        let rows = &self.rows;
        let row = || -> Result<AnswerListRow, TableError> {
            let external = match rows.required(&record, 2)? {
                "Y" => true,
                "N" => false,
                other => {
                    return Err(rows.error(
                        &record,
                        2,
                        FieldError::Value(UnknownValue::new("ExtDefinedYN", other)),
                    ));
                }
            };
            let sequence = rows
                .optional(&record, 5)
                .map(|text| {
                    text.parse::<u32>().map_err(|_| {
                        rows.optional_error(
                            &record,
                            5,
                            FieldError::Value(UnknownValue::new("sequence number", &text)),
                        )
                    })
                })
                .transpose()?;
            Ok(AnswerListRow {
                list: rows.prefixed(&record, 0, CodePrefix::AnswerList)?,
                list_name: rows.required(&record, 1)?.to_owned(),
                oid: rows.optional(&record, 0),
                external,
                external_code_system: rows.optional(&record, 1),
                external_link: rows.optional(&record, 2),
                answer: rows.optional_prefixed(&record, 3, CodePrefix::Answer)?,
                local_code: rows.optional(&record, 4),
                sequence,
                display_text: rows.optional(&record, 6),
                score: rows.optional(&record, 7),
            })
        };
        Some(row())
    }
}

/// Streams [`AnswerListLink`]s from `LoincAnswerListLink.csv` (spec/09).
#[derive(Debug)]
pub struct AnswerListLinkReader<R> {
    rows: Rows<R>,
}

impl<R: BufRead> AnswerListLinkReader<R> {
    /// Read the header row and prepare to read links.
    ///
    /// # Errors
    ///
    /// As for [`AnswerListReader::new`].
    pub fn new(reader: R) -> Result<Self, TableError> {
        Ok(Self {
            rows: Rows::new(
                reader,
                &ANSWER_LINK_REQUIRED_COLUMNS,
                &ANSWER_LINK_OPTIONAL_COLUMNS,
            )?,
        })
    }

    /// The line on which the most recently read row started.
    #[must_use]
    pub const fn line(&self) -> usize {
        self.rows.line()
    }

    /// The line on which the most recently read row ended (spec/05 rule 9).
    #[must_use]
    pub const fn last_line(&self) -> usize {
        self.rows.last_line()
    }
}

impl<R: BufRead> Iterator for AnswerListLinkReader<R> {
    type Item = Result<AnswerListLink, TableError>;

    fn next(&mut self) -> Option<Self::Item> {
        let record = match self.rows.next_record()? {
            Ok(record) => record,
            Err(e) => return Some(Err(e)),
        };
        let rows = &self.rows;
        let link = || -> Result<AnswerListLink, TableError> {
            let term = LoincCode::parse_published(rows.required(&record, 0)?)
                .map_err(|e| rows.error(&record, 0, FieldError::Code(e)))?;
            Ok(AnswerListLink {
                term,
                list: rows.prefixed(&record, 1, CodePrefix::AnswerList)?,
                link_type: rows.required(&record, 2)?.to_owned(),
                context: rows.optional(&record, 0),
                term_name: rows.optional(&record, 1),
                list_name: rows.optional(&record, 2),
            })
        };
        Some(link())
    }
}

/// One answer of an enumerated list.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct Answer {
    /// The answer's `LA` code.
    pub code: PrefixedCode,
    /// The answer's text, when present.
    pub display_text: Option<String>,
    /// The answer's sequence number, when present.
    pub sequence: Option<u32>,
    /// The answer's local code, when present.
    pub local_code: Option<String>,
    /// The answer's score, as published, when present.
    pub score: Option<String>,
}

/// Whether a list enumerates its answers or defers to another code system
/// (spec/09 rule 6).
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum AnswerListKind {
    /// The answers, in sequence order.
    Enumerated(Vec<Answer>),
    /// Defined outside LOINC.
    External {
        /// The code system the answers come from, when published.
        code_system: Option<String>,
        /// Where the list is defined, when published.
        link: Option<String>,
    },
}

/// An answer list (spec/09 rule 6).
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct AnswerList {
    /// The list's `LL` code.
    pub code: PrefixedCode,
    /// The list's name.
    pub name: String,
    /// The list's OID, when published.
    pub oid: Option<String>,
    /// Enumerated answers, or an external definition.
    pub kind: AnswerListKind,
}

impl AnswerList {
    /// The answers of an enumerated list; empty for an external one.
    #[must_use]
    pub fn answers(&self) -> &[Answer] {
        match &self.kind {
            AnswerListKind::Enumerated(answers) => answers,
            AnswerListKind::External { .. } => &[],
        }
    }

    /// Whether the list is defined outside LOINC.
    #[must_use]
    pub const fn is_external(&self) -> bool {
        matches!(self.kind, AnswerListKind::External { .. })
    }
}

/// A term's binding to an answer list (spec/09 rule 8).
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct AnswerBinding {
    /// The list's `LL` code.
    pub list: PrefixedCode,
    /// The link type, as published.
    pub link_type: String,
    /// Where the binding applies; `None` for everywhere.
    pub context: Option<String>,
}

/// Why an [`AnswerIndex`] could not be built (spec/09 rule 7).
#[derive(Debug)]
#[non_exhaustive]
pub enum AnswerIndexError {
    /// An error reading `AnswerList.csv`.
    Lists(TableError),
    /// An error reading `LoincAnswerListLink.csv`.
    Links(TableError),
    /// A row disagrees with earlier rows of its list on the name, on
    /// `ExtDefinedYN`, or on an OID, code system or link that both give.
    InconsistentList {
        /// The row's starting line in the list file.
        line: usize,
        /// The list's code.
        code: PrefixedCode,
    },
    /// An enumerated list's row has no answer code.
    MissingAnswer {
        /// The row's starting line in the list file.
        line: usize,
        /// The list's code.
        code: PrefixedCode,
    },
    /// A link names a list that is not in the list file.
    UnknownList {
        /// The link's starting line in the link file.
        line: usize,
        /// The list code the link names.
        code: PrefixedCode,
    },
}

impl fmt::Display for AnswerIndexError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Lists(e) => write!(f, "answer list file: {e}"),
            Self::Links(e) => write!(f, "answer list link file: {e}"),
            Self::InconsistentList { line, code } => write!(
                f,
                "answer list file: line {line}: {code} disagrees with its earlier rows"
            ),
            Self::MissingAnswer { line, code } => write!(
                f,
                "answer list file: line {line}: enumerated list {code} has a row without an answer"
            ),
            Self::UnknownList { line, code } => write!(
                f,
                "answer list link file: line {line}: list {code} is not in the answer list file"
            ),
        }
    }
}

impl Error for AnswerIndexError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Lists(e) | Self::Links(e) => Some(e),
            _ => None,
        }
    }
}

/// Answer lists by code, and each term's bindings (spec/09 rules 6-10).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AnswerIndex {
    lists: BTreeMap<PrefixedCode, AnswerList>,
    bindings: BTreeMap<LoincCode, Vec<AnswerBinding>>,
}

/// Sequence order: numbered answers first, by number; ties and unnumbered
/// answers keep file order (a stable sort).
fn sort_answers(answers: &mut [Answer]) {
    answers.sort_by_key(|a| (a.sequence.is_none(), a.sequence));
}

/// Keep the first value given for a list; `false` when a later row gives another.
fn merge(kept: &mut Option<String>, value: Option<String>) -> bool {
    match (kept.as_ref(), value) {
        (None, value) => {
            *kept = value;
            true
        }
        (Some(_), None) => true,
        (Some(first), Some(value)) => *first == value,
    }
}

impl AnswerIndex {
    /// Build an index from `AnswerList.csv` and `LoincAnswerListLink.csv`
    /// (spec/09 rules 6-8).
    ///
    /// # Errors
    ///
    /// See [`AnswerIndexError`].
    pub fn from_readers<L: BufRead, K: BufRead>(
        lists: L,
        links: K,
    ) -> Result<Self, AnswerIndexError> {
        let mut index = Self::default();
        let mut list_rows = AnswerListReader::new(lists).map_err(AnswerIndexError::Lists)?;
        while let Some(row) = list_rows.next() {
            let row = row.map_err(AnswerIndexError::Lists)?;
            let line = list_rows.line();
            let code = row.list;
            let list = index.lists.entry(code).or_insert_with(|| AnswerList {
                code,
                name: row.list_name.clone(),
                oid: row.oid.clone(),
                kind: if row.external {
                    AnswerListKind::External {
                        code_system: row.external_code_system.clone(),
                        link: row.external_link.clone(),
                    }
                } else {
                    AnswerListKind::Enumerated(Vec::new())
                },
            });
            if list.name != row.list_name || list.is_external() != row.external {
                return Err(AnswerIndexError::InconsistentList { line, code });
            }
            let mut agrees = merge(&mut list.oid, row.oid);
            if let AnswerListKind::External { code_system, link } = &mut list.kind {
                agrees &= merge(code_system, row.external_code_system);
                agrees &= merge(link, row.external_link);
            }
            if !agrees {
                return Err(AnswerIndexError::InconsistentList { line, code });
            }
            match (&mut list.kind, row.answer) {
                (AnswerListKind::External { .. }, _) => {}
                (AnswerListKind::Enumerated(_), None) => {
                    return Err(AnswerIndexError::MissingAnswer { line, code });
                }
                (AnswerListKind::Enumerated(answers), Some(answer)) => answers.push(Answer {
                    code: answer,
                    display_text: row.display_text,
                    sequence: row.sequence,
                    local_code: row.local_code,
                    score: row.score,
                }),
            }
        }
        for list in index.lists.values_mut() {
            if let AnswerListKind::Enumerated(answers) = &mut list.kind {
                sort_answers(answers);
            }
        }
        let mut link_rows = AnswerListLinkReader::new(links).map_err(AnswerIndexError::Links)?;
        while let Some(link) = link_rows.next() {
            let link = link.map_err(AnswerIndexError::Links)?;
            if !index.lists.contains_key(&link.list) {
                return Err(AnswerIndexError::UnknownList {
                    line: link_rows.line(),
                    code: link.list,
                });
            }
            let binding = AnswerBinding {
                list: link.list,
                link_type: link.link_type,
                context: link.context,
            };
            let bindings = index.bindings.entry(link.term).or_default();
            if !bindings.contains(&binding) {
                bindings.push(binding);
            }
        }
        Ok(index)
    }

    /// The list with this code.
    #[must_use]
    pub fn list(&self, code: PrefixedCode) -> Option<&AnswerList> {
        self.lists.get(&code)
    }

    /// The list with this code text, e.g. `"LL360-9"`; `None` for an
    /// invalid code as well as an absent one.
    #[must_use]
    pub fn list_str(&self, code: &str) -> Option<&AnswerList> {
        PrefixedCode::parse(code).ok().and_then(|c| self.list(c))
    }

    /// Every list, in list code order (spec/09 rule 6).
    pub fn lists(&self) -> impl Iterator<Item = &AnswerList> {
        self.lists.values()
    }

    /// How many lists the index holds.
    #[must_use]
    pub fn len(&self) -> usize {
        self.lists.len()
    }

    /// Whether the index holds no lists.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.lists.is_empty()
    }

    /// A term's bindings, in file order (spec/09 rule 8); empty when it has none.
    #[must_use]
    pub fn bindings(&self, term: LoincCode) -> &[AnswerBinding] {
        self.bindings.get(&term).map_or(&[], Vec::as_slice)
    }

    /// A term's answer list in `context` (spec/09 rule 9): the binding for
    /// exactly that context, else the one with no context, else `None`.
    /// Pass `None` to ask for the context-free binding only.
    #[must_use]
    pub fn answer_list(&self, term: LoincCode, context: Option<&str>) -> Option<&AnswerList> {
        let bindings = self.bindings(term);
        let exact = context.and_then(|c| bindings.iter().find(|b| b.context.as_deref() == Some(c)));
        exact
            .or_else(|| bindings.iter().find(|b| b.context.is_none()))
            .and_then(|b| self.lists.get(&b.list))
    }
}
