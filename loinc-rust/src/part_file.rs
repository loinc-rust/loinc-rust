//! Streaming readers for the LOINC Part file (`Part.csv`) and its primary
//! term links (`LoincPartLink_Primary.csv`), per spec/07-part-file.md.

use crate::code::LoincCode;
use crate::csv::{CsvReader, CsvRecord};
use crate::prefixed::{CodePrefix, PrefixedCode};
use crate::table::{FieldError, TableError};
use std::io::BufRead;

/// One row of `Part.csv`: a LOINC Part (spec/07 rules 3, 5, 7).
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct LoincPart {
    /// The Part's `LP` code (`PartNumber`).
    pub code: PrefixedCode,
    /// The Part type (`PartTypeName`), such as `COMPONENT` or `CLASS`.
    pub part_type: String,
    /// The Part's name (`PartName`).
    pub name: String,
    /// The Part's display name (`PartDisplayName`), when present.
    pub display_name: Option<String>,
    /// The Part's status (`Status`), as published.
    pub status: String,
}

/// One row of `LoincPartLink_Primary.csv`: a term linked to one of its
/// primary Parts (spec/07 rules 4-8).
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct PartLink {
    /// The term end of the link (`LoincNumber`).
    pub term: LoincCode,
    /// The Part end of the link (`PartNumber`).
    pub part: PrefixedCode,
    /// The Part type (`PartTypeName`).
    pub part_type: String,
    /// The link type (`LinkTypeName`), such as `Primary`.
    pub link_type: String,
    /// The term property the Part fills (`Property`), as published.
    pub property: String,
    /// The term's long common name (`LongCommonName`), when present.
    pub term_name: Option<String>,
    /// The Part's name (`PartName`), when present.
    pub part_name: Option<String>,
    /// The Part's code system (`PartCodeSystem`), when present.
    pub part_code_system: Option<String>,
}

/// Header positions and row decoding shared by both readers.
#[derive(Debug)]
struct Rows<R> {
    csv: CsvReader<R>,
    required_names: &'static [&'static str],
    optional_names: &'static [&'static str],
    required: Vec<usize>,
    optional: Vec<Option<usize>>,
    width: usize,
    line: usize,
}

impl<R: BufRead> Rows<R> {
    /// Read the header and find each column by name (spec/07 rule 2).
    fn new(
        reader: R,
        required_names: &'static [&'static str],
        optional_names: &'static [&'static str],
    ) -> Result<Self, TableError> {
        let mut csv = CsvReader::new(reader);
        let header = csv.next().ok_or(TableError::MissingHeader)??;
        let position = |name: &str| header.fields.iter().position(|h| h.trim() == name);
        let required = required_names
            .iter()
            .map(|&name| position(name).ok_or(TableError::MissingColumn { name }))
            .collect::<Result<Vec<usize>, TableError>>()?;
        let optional = optional_names.iter().map(|name| position(name)).collect();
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
    fn next_record(&mut self) -> Option<Result<CsvRecord, TableError>> {
        loop {
            let record = match self.csv.next()? {
                Ok(record) => record,
                Err(e) => return Some(Err(e.into())),
            };
            self.line = record.line;
            if record.fields.len() == 1 && record.fields.first().is_some_and(String::is_empty) {
                continue;
            }
            if record.fields.len() != self.width {
                return Some(Err(TableError::FieldCount {
                    line: record.line,
                    expected: self.width,
                    found: record.fields.len(),
                }));
            }
            return Some(Ok(record));
        }
    }

    fn error(&self, record: &CsvRecord, index: usize, error: FieldError) -> TableError {
        TableError::Field {
            line: record.line,
            column: self.required_names.get(index).copied().unwrap_or(""),
            error,
        }
    }

    /// A required column's trimmed value; empty is an error.
    fn required<'a>(&self, record: &'a CsvRecord, index: usize) -> Result<&'a str, TableError> {
        let value = self
            .required
            .get(index)
            .and_then(|&i| record.fields.get(i))
            .map_or("", |s| s.trim());
        if value.is_empty() {
            Err(self.error(record, index, FieldError::Empty))
        } else {
            Ok(value)
        }
    }

    /// An optional column's trimmed value; `None` when absent or empty.
    fn optional(&self, record: &CsvRecord, index: usize) -> Option<String> {
        debug_assert!(index < self.optional_names.len());
        self.optional
            .get(index)
            .copied()
            .flatten()
            .and_then(|i| record.fields.get(i))
            .map(|s| s.trim())
            .filter(|s| !s.is_empty())
            .map(str::to_owned)
    }

    /// A required column holding an `LP` code (spec/07 rule 5).
    fn part_code(&self, record: &CsvRecord, index: usize) -> Result<PrefixedCode, TableError> {
        let code = PrefixedCode::parse(self.required(record, index)?)
            .map_err(|e| self.error(record, index, FieldError::Code(e)))?;
        if code.prefix() == CodePrefix::Part {
            Ok(code)
        } else {
            Err(self.error(
                record,
                index,
                FieldError::WrongPrefix {
                    expected: CodePrefix::Part,
                    found: code.prefix(),
                },
            ))
        }
    }
}

/// Columns `Part.csv` must have (spec/07 rule 3).
pub const PART_REQUIRED_COLUMNS: [&str; 4] = ["PartNumber", "PartTypeName", "PartName", "Status"];

/// Columns read from `Part.csv` when present (spec/07 rule 3).
pub const PART_OPTIONAL_COLUMNS: [&str; 1] = ["PartDisplayName"];

/// Streams [`LoincPart`]s from `Part.csv` (spec/07).
///
/// An invalid row yields an error naming its line and column, and reading
/// continues with the next row.
#[derive(Debug)]
pub struct PartReader<R> {
    rows: Rows<R>,
}

impl<R: BufRead> PartReader<R> {
    /// Read the header row and prepare to read Parts.
    ///
    /// # Errors
    ///
    /// [`TableError::MissingHeader`] for empty input,
    /// [`TableError::MissingColumn`] for a header without a required
    /// column, or a CSV error in the header itself.
    pub fn new(reader: R) -> Result<Self, TableError> {
        Ok(Self {
            rows: Rows::new(reader, &PART_REQUIRED_COLUMNS, &PART_OPTIONAL_COLUMNS)?,
        })
    }

    /// The line on which the most recently read row started.
    #[must_use]
    pub const fn line(&self) -> usize {
        self.rows.line
    }
}

impl<R: BufRead> Iterator for PartReader<R> {
    type Item = Result<LoincPart, TableError>;

    fn next(&mut self) -> Option<Self::Item> {
        let record = match self.rows.next_record()? {
            Ok(record) => record,
            Err(e) => return Some(Err(e)),
        };
        let rows = &self.rows;
        let part = || -> Result<LoincPart, TableError> {
            Ok(LoincPart {
                code: rows.part_code(&record, 0)?,
                part_type: rows.required(&record, 1)?.to_owned(),
                name: rows.required(&record, 2)?.to_owned(),
                status: rows.required(&record, 3)?.to_owned(),
                display_name: rows.optional(&record, 0),
            })
        };
        Some(part())
    }
}

/// Columns `LoincPartLink_Primary.csv` must have (spec/07 rule 4).
pub const LINK_REQUIRED_COLUMNS: [&str; 5] = [
    "LoincNumber",
    "PartNumber",
    "PartTypeName",
    "LinkTypeName",
    "Property",
];

/// Columns read from `LoincPartLink_Primary.csv` when present (spec/07 rule 4).
pub const LINK_OPTIONAL_COLUMNS: [&str; 3] = ["LongCommonName", "PartName", "PartCodeSystem"];

/// Streams [`PartLink`]s from `LoincPartLink_Primary.csv` (spec/07).
///
/// Rows come back in file order, repeats included (spec/07 rule 8). An
/// invalid row yields an error naming its line and column, and reading
/// continues with the next row.
#[derive(Debug)]
pub struct PartLinkReader<R> {
    rows: Rows<R>,
}

impl<R: BufRead> PartLinkReader<R> {
    /// Read the header row and prepare to read links.
    ///
    /// # Errors
    ///
    /// As for [`PartReader::new`].
    pub fn new(reader: R) -> Result<Self, TableError> {
        Ok(Self {
            rows: Rows::new(reader, &LINK_REQUIRED_COLUMNS, &LINK_OPTIONAL_COLUMNS)?,
        })
    }

    /// The line on which the most recently read row started.
    #[must_use]
    pub const fn line(&self) -> usize {
        self.rows.line
    }
}

impl<R: BufRead> Iterator for PartLinkReader<R> {
    type Item = Result<PartLink, TableError>;

    fn next(&mut self) -> Option<Self::Item> {
        let record = match self.rows.next_record()? {
            Ok(record) => record,
            Err(e) => return Some(Err(e)),
        };
        let rows = &self.rows;
        let link = || -> Result<PartLink, TableError> {
            let term = LoincCode::parse_published(rows.required(&record, 0)?)
                .map_err(|e| rows.error(&record, 0, FieldError::Code(e)))?;
            Ok(PartLink {
                term,
                part: rows.part_code(&record, 1)?,
                part_type: rows.required(&record, 2)?.to_owned(),
                link_type: rows.required(&record, 3)?.to_owned(),
                property: rows.required(&record, 4)?.to_owned(),
                term_name: rows.optional(&record, 0),
                part_name: rows.optional(&record, 1),
                part_code_system: rows.optional(&record, 2),
            })
        };
        Some(link())
    }
}
