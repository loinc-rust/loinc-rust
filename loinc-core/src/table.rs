//! A streaming reader for the LOINC table, `Loinc.csv`, per
//! spec/05-loinc-table.md.

use crate::code::{CodeError, LoincCode};
use crate::csv::{CsvError, CsvRecord};
use crate::parts::Parts;
use crate::prefixed::CodePrefix;
use crate::rows::Rows;
use crate::term::{LoincTerm, split_related_names};
use crate::unknown::UnknownValue;
use std::error::Error;
use std::fmt;
use std::io::BufRead;

/// Columns a `Loinc.csv` header must contain (spec/05 rule 4).
pub const REQUIRED_COLUMNS: [&str; 11] = [
    "LOINC_NUM",
    "COMPONENT",
    "PROPERTY",
    "TIME_ASPCT",
    "SYSTEM",
    "SCALE_TYP",
    "METHOD_TYP",
    "CLASS",
    "CLASSTYPE",
    "STATUS",
    "LONG_COMMON_NAME",
];

// Indexes into REQUIRED_COLUMNS.
const LOINC_NUM: usize = 0;
const COMPONENT: usize = 1;
const PROPERTY: usize = 2;
const TIME_ASPCT: usize = 3;
const SYSTEM: usize = 4;
const SCALE_TYP: usize = 5;
const METHOD_TYP: usize = 6;
const CLASS: usize = 7;
const CLASSTYPE: usize = 8;
const STATUS: usize = 9;
const LONG_COMMON_NAME: usize = 10;

/// Columns read when present (spec/05 rule 5).
pub const OPTIONAL_COLUMNS: [&str; 6] = [
    "SHORTNAME",
    "DisplayName",
    "CONSUMER_NAME",
    "EXAMPLE_UCUM_UNITS",
    "ORDER_OBS",
    "RELATEDNAMES2",
];

// Indexes into OPTIONAL_COLUMNS.
const SHORTNAME: usize = 0;
const DISPLAY_NAME: usize = 1;
const CONSUMER_NAME: usize = 2;
const EXAMPLE_UCUM_UNITS: usize = 3;
const ORDER_OBS: usize = 4;
const RELATEDNAMES2: usize = 5;

/// Why one field could not be read.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum FieldError {
    /// A required value was empty.
    Empty,
    /// `LOINC_NUM` is not a valid LOINC code.
    Code(CodeError),
    /// A coded column held an unknown value.
    Value(UnknownValue),
    /// A prefixed code with the wrong prefix, such as an `LA` code where an
    /// `LP` code belongs (spec/07 rule 5).
    WrongPrefix {
        /// The prefix the column requires.
        expected: CodePrefix,
        /// The prefix the value had.
        found: CodePrefix,
    },
}

impl fmt::Display for FieldError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Empty => f.write_str("required value is empty"),
            Self::Code(e) => e.fmt(f),
            Self::Value(e) => e.fmt(f),
            Self::WrongPrefix { expected, found } => {
                write!(f, "expected an {expected} code, found an {found} code")
            }
        }
    }
}

impl Error for FieldError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Code(e) => Some(e),
            Self::Value(e) => Some(e),
            Self::Empty | Self::WrongPrefix { .. } => None,
        }
    }
}

/// An error reading the LOINC table or an accessory file. Every row-level
/// error names its line.
#[derive(Debug)]
#[non_exhaustive]
pub enum TableError {
    /// The CSV itself was unreadable.
    Csv(CsvError),
    /// The input had no header row.
    MissingHeader,
    /// The header lacks a required column.
    MissingColumn {
        /// The missing column's name.
        name: &'static str,
    },
    /// The header repeats a column the reader uses (spec/05 rule 4).
    DuplicateColumn {
        /// The repeated column's name.
        name: &'static str,
    },
    /// A row's field count differs from the header's.
    FieldCount {
        /// The row's starting line.
        line: usize,
        /// Fields in the header.
        expected: usize,
        /// Fields in the row.
        found: usize,
    },
    /// One field of a row is invalid.
    Field {
        /// The row's starting line.
        line: usize,
        /// The column name.
        column: &'static str,
        /// What is wrong with it.
        error: FieldError,
    },
    /// Two rows share a code (raised by [`crate::LoincStore::from_reader`]).
    DuplicateCode {
        /// The second row's starting line.
        line: usize,
        /// The repeated code.
        code: LoincCode,
    },
}

impl fmt::Display for TableError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Csv(e) => e.fmt(f),
            Self::MissingHeader => f.write_str("there is no header row"),
            Self::MissingColumn { name } => {
                write!(f, "the header has no {name} column")
            }
            Self::DuplicateColumn { name } => {
                write!(f, "the header has more than one {name} column")
            }
            Self::FieldCount {
                line,
                expected,
                found,
            } => write!(f, "line {line}: {found} fields, expected {expected}"),
            Self::Field {
                line,
                column,
                error,
            } => write!(f, "line {line}: {column}: {error}"),
            Self::DuplicateCode { line, code } => write!(f, "line {line}: duplicate code {code}"),
        }
    }
}

impl Error for TableError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Csv(e) => Some(e),
            Self::Field { error, .. } => Some(error),
            _ => None,
        }
    }
}

impl From<CsvError> for TableError {
    fn from(e: CsvError) -> Self {
        Self::Csv(e)
    }
}

/// Decode one row of the table.
fn term<R: BufRead>(rows: &Rows<R>, record: &CsvRecord) -> Result<LoincTerm, TableError> {
    let text = |index| rows.required(record, index).map(str::to_owned);
    let code = LoincCode::parse_published(rows.raw(record, LOINC_NUM))
        .map_err(|e| rows.error(record, LOINC_NUM, FieldError::Code(e)))?;
    let method = rows.raw(record, METHOD_TYP);
    Ok(LoincTerm {
        code,
        parts: Parts {
            component: text(COMPONENT)?,
            property: text(PROPERTY)?,
            time: text(TIME_ASPCT)?,
            system: text(SYSTEM)?,
            scale: parsed(rows, record, SCALE_TYP)?,
            method: (!method.is_empty()).then(|| method.to_owned()),
        },
        class: text(CLASS)?,
        class_type: parsed(rows, record, CLASSTYPE)?,
        status: parsed(rows, record, STATUS)?,
        long_common_name: text(LONG_COMMON_NAME)?,
        short_name: rows.optional(record, SHORTNAME),
        display_name: rows.optional(record, DISPLAY_NAME),
        consumer_name: rows.optional(record, CONSUMER_NAME),
        example_ucum_units: rows.optional(record, EXAMPLE_UCUM_UNITS),
        order_obs: rows.optional(record, ORDER_OBS),
        related_names: rows
            .optional(record, RELATEDNAMES2)
            .map_or_else(Vec::new, |names| split_related_names(&names)),
    })
}

/// A required column holding one of a closed set of codes (spec/04 rule 5).
fn parsed<R: BufRead, T: std::str::FromStr<Err = UnknownValue>>(
    rows: &Rows<R>,
    record: &CsvRecord,
    index: usize,
) -> Result<T, TableError> {
    rows.raw(record, index)
        .parse()
        .map_err(|e| rows.error(record, index, FieldError::Value(e)))
}

/// Streams [`LoincTerm`]s from a `Loinc.csv` file (spec/05).
///
/// Columns are found by header name, so their order and any extra columns
/// do not matter (spec/05 rule 4). An invalid row yields an error naming its
/// line and column, and reading continues with the next row.
#[derive(Debug)]
pub struct LoincTableReader<R> {
    rows: Rows<R>,
}

impl<R: BufRead> LoincTableReader<R> {
    /// Read the header row and prepare to read terms.
    ///
    /// # Errors
    ///
    /// [`TableError::MissingHeader`] for empty input,
    /// [`TableError::MissingColumn`] for a header without a required
    /// column, [`TableError::DuplicateColumn`] for one that repeats a column
    /// this reader uses, or a CSV error in the header itself.
    pub fn new(reader: R) -> Result<Self, TableError> {
        Ok(Self {
            rows: Rows::new(reader, &REQUIRED_COLUMNS, &OPTIONAL_COLUMNS)?,
        })
    }

    /// The line on which the most recently read row started.
    #[must_use]
    pub const fn line(&self) -> usize {
        self.rows.line()
    }

    /// The line on which the most recently read row ended. After an error,
    /// a value above [`Self::line`] means the bad row took in the lines
    /// between, which may hold good rows if a quote was never closed
    /// (spec/05 rule 9).
    #[must_use]
    pub const fn last_line(&self) -> usize {
        self.rows.last_line()
    }
}

impl<R: BufRead> Iterator for LoincTableReader<R> {
    type Item = Result<LoincTerm, TableError>;

    fn next(&mut self) -> Option<Self::Item> {
        let record = self.rows.next_record()?;
        Some(record.and_then(|record| term(&self.rows, &record)))
    }
}
