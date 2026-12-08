//! A streaming reader for the LOINC table, `Loinc.csv`, per
//! spec/05-loinc-table.md.

use crate::code::{CodeError, LoincCode};
use crate::csv::{CsvError, CsvReader, CsvRecord};
use crate::parts::Parts;
use crate::prefixed::CodePrefix;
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

/// An error reading the LOINC table. Every row-level error names its line.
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
            Self::MissingHeader => f.write_str("the LOINC table has no header row"),
            Self::MissingColumn { name } => {
                write!(f, "the LOINC table header has no {name} column")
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
            _ => None,
        }
    }
}

impl From<CsvError> for TableError {
    fn from(e: CsvError) -> Self {
        Self::Csv(e)
    }
}

/// Column positions resolved from the header row.
#[derive(Clone, Debug)]
struct Columns {
    required: [usize; 11],
    optional: [Option<usize>; 6],
    width: usize,
}

impl Columns {
    fn from_header(header: &[String]) -> Result<Self, TableError> {
        let position = |name: &str| header.iter().position(|h| h.trim() == name);
        let mut required = [0; 11];
        for (slot, name) in required.iter_mut().zip(REQUIRED_COLUMNS) {
            *slot = position(name).ok_or(TableError::MissingColumn { name })?;
        }
        let optional = OPTIONAL_COLUMNS.map(position);
        Ok(Self {
            required,
            optional,
            width: header.len(),
        })
    }
}

/// One row being decoded.
struct Row<'a> {
    record: &'a CsvRecord,
    columns: &'a Columns,
}

impl Row<'_> {
    fn error(&self, column: &'static str, error: FieldError) -> TableError {
        TableError::Field {
            line: self.record.line,
            column,
            error,
        }
    }

    /// A required column's value (spec/05 rule 6: surrounding whitespace is
    /// trimmed), possibly empty.
    fn raw(&self, index: usize) -> (&'static str, &str) {
        let name = REQUIRED_COLUMNS.get(index).copied().unwrap_or("");
        let value = self
            .columns
            .required
            .get(index)
            .and_then(|&i| self.record.fields.get(i))
            .map_or("", |s| s.trim());
        (name, value)
    }

    fn required(&self, index: usize) -> Result<String, TableError> {
        match self.raw(index) {
            (name, "") => Err(self.error(name, FieldError::Empty)),
            (_, value) => Ok(value.to_owned()),
        }
    }

    fn parsed<T: std::str::FromStr<Err = UnknownValue>>(
        &self,
        index: usize,
    ) -> Result<T, TableError> {
        let (name, value) = self.raw(index);
        value
            .parse()
            .map_err(|e| self.error(name, FieldError::Value(e)))
    }

    /// An optional column's value: `None` when absent or empty.
    fn optional(&self, index: usize) -> Option<String> {
        self.columns
            .optional
            .get(index)
            .copied()
            .flatten()
            .and_then(|i| self.record.fields.get(i))
            .map(|s| s.trim())
            .filter(|s| !s.is_empty())
            .map(str::to_owned)
    }

    fn term(&self) -> Result<LoincTerm, TableError> {
        let (code_column, code_text) = self.raw(LOINC_NUM);
        let code = LoincCode::parse_published(code_text)
            .map_err(|e| self.error(code_column, FieldError::Code(e)))?;
        let (_, method) = self.raw(METHOD_TYP);
        Ok(LoincTerm {
            code,
            parts: Parts {
                component: self.required(COMPONENT)?,
                property: self.required(PROPERTY)?,
                time: self.required(TIME_ASPCT)?,
                system: self.required(SYSTEM)?,
                scale: self.parsed(SCALE_TYP)?,
                method: (!method.is_empty()).then(|| method.to_owned()),
            },
            class: self.required(CLASS)?,
            class_type: self.parsed(CLASSTYPE)?,
            status: self.parsed(STATUS)?,
            long_common_name: self.required(LONG_COMMON_NAME)?,
            short_name: self.optional(SHORTNAME),
            display_name: self.optional(DISPLAY_NAME),
            consumer_name: self.optional(CONSUMER_NAME),
            example_ucum_units: self.optional(EXAMPLE_UCUM_UNITS),
            order_obs: self.optional(ORDER_OBS),
            related_names: match self.optional(RELATEDNAMES2) {
                Some(text) => split_related_names(&text),
                None => Vec::new(),
            },
        })
    }
}

/// Streams [`LoincTerm`]s from a `Loinc.csv` file (spec/05).
///
/// Columns are found by header name, so their order and any extra columns
/// do not matter (spec/05 rule 4). An invalid row yields an error naming its
/// line and column, and reading continues with the next row.
#[derive(Debug)]
pub struct LoincTableReader<R> {
    csv: CsvReader<R>,
    columns: Columns,
    line: usize,
}

impl<R: BufRead> LoincTableReader<R> {
    /// Read the header row and prepare to read terms.
    ///
    /// # Errors
    ///
    /// [`TableError::MissingHeader`] for empty input,
    /// [`TableError::MissingColumn`] for a header without a required
    /// column, or a CSV error in the header itself.
    pub fn new(reader: R) -> Result<Self, TableError> {
        let mut csv = CsvReader::new(reader);
        let header = csv.next().ok_or(TableError::MissingHeader)??;
        let columns = Columns::from_header(&header.fields)?;
        Ok(Self {
            csv,
            columns,
            line: header.line,
        })
    }

    /// The line on which the most recently read row started.
    #[must_use]
    pub const fn line(&self) -> usize {
        self.line
    }
}

impl<R: BufRead> Iterator for LoincTableReader<R> {
    type Item = Result<LoincTerm, TableError>;

    fn next(&mut self) -> Option<Self::Item> {
        loop {
            let record = match self.csv.next()? {
                Ok(record) => record,
                Err(e) => return Some(Err(e.into())),
            };
            self.line = record.line;
            // Blank lines are skipped (spec/05 rule 3).
            if record.fields.len() == 1 && record.fields.first().is_some_and(String::is_empty) {
                continue;
            }
            if record.fields.len() != self.columns.width {
                return Some(Err(TableError::FieldCount {
                    line: record.line,
                    expected: self.columns.width,
                    found: record.fields.len(),
                }));
            }
            let row = Row {
                record: &record,
                columns: &self.columns,
            };
            return Some(row.term());
        }
    }
}
