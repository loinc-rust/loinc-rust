//! Row reading shared by every table reader (spec/05, spec/07, spec/09):
//! columns found by header name, blank lines skipped, values trimmed, and
//! each bad row its own error naming its line and column.

use crate::csv::{CsvReader, CsvRecord};
use crate::prefixed::{CodePrefix, PrefixedCode};
use crate::table::{FieldError, TableError};
use std::io::BufRead;

/// Header positions and row decoding shared by every table reader.
#[derive(Debug)]
pub(crate) struct Rows<R> {
    csv: CsvReader<R>,
    required_names: &'static [&'static str],
    optional_names: &'static [&'static str],
    required: Vec<usize>,
    optional: Vec<Option<usize>>,
    width: usize,
    line: usize,
}

impl<R: BufRead> Rows<R> {
    /// Read the header and find each column by name (spec/05 rule 4, spec/07
    /// rule 2).
    pub(crate) fn new(
        reader: R,
        required_names: &'static [&'static str],
        optional_names: &'static [&'static str],
    ) -> Result<Self, TableError> {
        let mut csv = CsvReader::new(reader);
        let header = csv.next().ok_or(TableError::MissingHeader)??;
        let position = |name: &'static str| {
            let mut found = header
                .fields
                .iter()
                .enumerate()
                .filter(|(_, h)| h.trim() == name)
                .map(|(i, _)| i);
            match (found.next(), found.next()) {
                (_, Some(_)) => Err(TableError::DuplicateColumn { name }),
                (first, None) => Ok(first),
            }
        };
        let required = required_names
            .iter()
            .map(|&name| position(name)?.ok_or(TableError::MissingColumn { name }))
            .collect::<Result<Vec<usize>, TableError>>()?;
        let optional = optional_names
            .iter()
            .map(|&name| position(name))
            .collect::<Result<Vec<Option<usize>>, TableError>>()?;
        Ok(Self {
            csv,
            required_names,
            optional_names,
            required,
            optional,
            width: header.fields.len(),
            line: header.line,
        })
    }

    /// The next non-blank record with the header's width (spec/07 rule 1).
    pub(crate) fn next_record(&mut self) -> Option<Result<CsvRecord, TableError>> {
        let record = match self.csv.next()? {
            Ok(record) => record,
            Err(e) => {
                if let Some(line) = e.line() {
                    self.line = line;
                }
                return Some(Err(e.into()));
            }
        };
        self.line = record.line;
        if record.fields.len() != self.width {
            return Some(Err(TableError::FieldCount {
                line: record.line,
                expected: self.width,
                found: record.fields.len(),
            }));
        }
        Some(Ok(record))
    }

    pub(crate) fn error(&self, record: &CsvRecord, index: usize, error: FieldError) -> TableError {
        TableError::Field {
            line: record.line,
            column: self.required_names.get(index).copied().unwrap_or(""),
            error,
        }
    }

    /// A required column's trimmed value, possibly empty (spec/05 rule 6).
    pub(crate) fn raw<'a>(&self, record: &'a CsvRecord, index: usize) -> &'a str {
        self.required
            .get(index)
            .and_then(|&i| record.fields.get(i))
            .map_or("", |s| s.trim())
    }

    /// A required column's trimmed value; empty is an error.
    pub(crate) fn required<'a>(
        &self,
        record: &'a CsvRecord,
        index: usize,
    ) -> Result<&'a str, TableError> {
        let value = self.raw(record, index);
        if value.is_empty() {
            Err(self.error(record, index, FieldError::Empty))
        } else {
            Ok(value)
        }
    }

    /// An optional column's trimmed value; `None` when absent or empty.
    pub(crate) fn optional(&self, record: &CsvRecord, index: usize) -> Option<String> {
        self.optional
            .get(index)
            .copied()
            .flatten()
            .and_then(|i| record.fields.get(i))
            .map(|s| s.trim())
            .filter(|s| !s.is_empty())
            .map(str::to_owned)
    }

    /// The line on which the most recently read row started.
    pub(crate) const fn line(&self) -> usize {
        self.line
    }

    /// The end of the most recent record (spec/05 rule 9).
    pub(crate) const fn last_line(&self) -> usize {
        self.csv.last_line()
    }

    /// An optional column's error, naming that column.
    pub(crate) fn optional_error(
        &self,
        record: &CsvRecord,
        index: usize,
        error: FieldError,
    ) -> TableError {
        TableError::Field {
            line: record.line,
            column: self.optional_names.get(index).copied().unwrap_or(""),
            error,
        }
    }

    /// A required column holding a code with `prefix` (spec/07 rule 5,
    /// spec/09 rule 3).
    pub(crate) fn prefixed(
        &self,
        record: &CsvRecord,
        index: usize,
        prefix: CodePrefix,
    ) -> Result<PrefixedCode, TableError> {
        let text = self.required(record, index)?;
        check_prefix(text, prefix).map_err(|e| self.error(record, index, e))
    }

    /// An optional column holding a code with `prefix`; `None` when absent or empty.
    pub(crate) fn optional_prefixed(
        &self,
        record: &CsvRecord,
        index: usize,
        prefix: CodePrefix,
    ) -> Result<Option<PrefixedCode>, TableError> {
        self.optional(record, index)
            .map(|text| {
                check_prefix(&text, prefix).map_err(|e| self.optional_error(record, index, e))
            })
            .transpose()
    }
}

/// Parse a prefixed code and require `prefix`.
fn check_prefix(text: &str, prefix: CodePrefix) -> Result<PrefixedCode, FieldError> {
    let code = PrefixedCode::parse(text).map_err(FieldError::Code)?;
    if code.prefix() == prefix {
        Ok(code)
    } else {
        Err(FieldError::WrongPrefix {
            expected: prefix,
            found: code.prefix(),
        })
    }
}
