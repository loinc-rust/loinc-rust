//! Streaming readers for the LOINC Part file (`Part.csv`) and its primary
//! term links (`LoincPartLink_Primary.csv`), per spec/07-part-file.md.

use crate::code::LoincCode;
use crate::prefixed::{CodePrefix, PrefixedCode};
use crate::rows::Rows;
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
    /// column, [`TableError::DuplicateColumn`] for one that repeats a column
    /// this reader uses, or a CSV error in the header itself.
    pub fn new(reader: R) -> Result<Self, TableError> {
        Ok(Self {
            rows: Rows::new(reader, &PART_REQUIRED_COLUMNS, &PART_OPTIONAL_COLUMNS)?,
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
                code: rows.prefixed(&record, 0, CodePrefix::Part)?,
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
        self.rows.line()
    }

    /// The line on which the most recently read row ended (spec/05 rule 9).
    #[must_use]
    pub const fn last_line(&self) -> usize {
        self.rows.last_line()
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
                part: rows.prefixed(&record, 1, CodePrefix::Part)?,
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
