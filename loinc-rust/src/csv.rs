//! A minimal RFC 4180 CSV reader for LOINC release files, per
//! spec/05-loinc-table.md rules 1-3.

use std::error::Error;
use std::fmt;
use std::io::{self, BufRead};

/// One CSV record and the line it started on (1-based).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CsvRecord {
    /// The physical line on which the record starts.
    pub line: usize,
    /// The unquoted field values.
    pub fields: Vec<String>,
}

/// A CSV syntax or I/O error.
#[derive(Debug)]
#[non_exhaustive]
pub enum CsvError {
    /// Reading the underlying source failed.
    Io(io::Error),
    /// A quoted field was still open at end of input.
    UnterminatedQuote {
        /// The line on which the record started.
        line: usize,
    },
    /// A `"` inside an unquoted field.
    StrayQuote {
        /// The line on which the record started.
        line: usize,
    },
    /// Text between a closing `"` and the next `,` or end of record.
    TextAfterQuote {
        /// The line on which the record started.
        line: usize,
    },
    /// More lines than a `usize` can count.
    LineOverflow,
}

impl fmt::Display for CsvError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(e) => write!(f, "I/O error: {e}"),
            Self::UnterminatedQuote { line } => {
                write!(f, "line {line}: quoted field is never closed")
            }
            Self::StrayQuote { line } => write!(f, "line {line}: '\"' inside an unquoted field"),
            Self::TextAfterQuote { line } => {
                write!(f, "line {line}: text after a closing '\"'")
            }
            Self::LineOverflow => f.write_str("too many lines to count"),
        }
    }
}

impl Error for CsvError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Io(e) => Some(e),
            _ => None,
        }
    }
}

/// Streams [`CsvRecord`]s from a reader. Quoted fields may contain commas,
/// `""` escapes, and line breaks; a leading UTF-8 byte order mark is
/// skipped; `\n` and `\r\n` line endings are both accepted. Empty lines
/// outside quoted fields are skipped (spec/05 rule 3).
#[derive(Debug)]
pub struct CsvReader<R> {
    reader: R,
    line: usize,
    done: bool,
}

impl<R: BufRead> CsvReader<R> {
    /// Wrap a buffered reader.
    pub const fn new(reader: R) -> Self {
        Self {
            reader,
            line: 0,
            done: false,
        }
    }

    /// Read one physical line into `buf`; `Ok(false)` at end of input.
    fn read_line(&mut self, buf: &mut String) -> Result<bool, CsvError> {
        let n = self.reader.read_line(buf).map_err(CsvError::Io)?;
        if n == 0 {
            return Ok(false);
        }
        self.line = self.line.checked_add(1).ok_or(CsvError::LineOverflow)?;
        Ok(true)
    }

    fn read_record(&mut self) -> Result<Option<CsvRecord>, CsvError> {
        let mut buf = String::new();
        // Skip blank lines only at record boundaries, before unquoting
        // would make a single quoted empty field indistinguishable.
        loop {
            if !self.read_line(&mut buf)? {
                return Ok(None);
            }
            if self.line == 1 && buf.starts_with('\u{feff}') {
                buf.remove(0);
            }
            if !matches!(buf.as_str(), "" | "\n" | "\r\n") {
                break;
            }
            buf.clear();
        }
        let line = self.line;
        // A record continues onto the next line while a quoted field is
        // still open at the end of what has been read (spec/05 rule 2).
        loop {
            let text = buf
                .strip_suffix('\n')
                .map_or(buf.as_str(), |s| s.strip_suffix('\r').unwrap_or(s));
            if let Some(fields) = parse_record(text, line)? {
                return Ok(Some(CsvRecord { line, fields }));
            }
            if !self.read_line(&mut buf)? {
                return Err(CsvError::UnterminatedQuote { line });
            }
        }
    }
}

impl<R: BufRead> Iterator for CsvReader<R> {
    type Item = Result<CsvRecord, CsvError>;

    fn next(&mut self) -> Option<Self::Item> {
        if self.done {
            return None;
        }
        match self.read_record() {
            Ok(Some(record)) => Some(Ok(record)),
            Ok(None) => {
                self.done = true;
                None
            }
            Err(e) => {
                // An I/O error may repeat forever; a syntax error is local
                // to one record, so reading can go on.
                if matches!(e, CsvError::Io(_) | CsvError::LineOverflow) {
                    self.done = true;
                }
                Some(Err(e))
            }
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum State {
    FieldStart,
    Unquoted,
    Quoted,
    QuoteInQuoted,
}

/// Split one logical record (no trailing line break) into fields;
/// `Ok(None)` when a quoted field is still open at the end of `text`.
fn parse_record(text: &str, line: usize) -> Result<Option<Vec<String>>, CsvError> {
    let mut fields = Vec::new();
    let mut field = String::new();
    let mut state = State::FieldStart;
    for c in text.chars() {
        state = match (state, c) {
            (State::FieldStart | State::Unquoted | State::QuoteInQuoted, ',') => {
                fields.push(std::mem::take(&mut field));
                State::FieldStart
            }
            (State::FieldStart, '"') => State::Quoted,
            (State::Unquoted, '"') => return Err(CsvError::StrayQuote { line }),
            (State::FieldStart | State::Unquoted, c) => {
                field.push(c);
                State::Unquoted
            }
            (State::Quoted, '"') => State::QuoteInQuoted,
            (State::Quoted, c) => {
                field.push(c);
                State::Quoted
            }
            (State::QuoteInQuoted, '"') => {
                field.push('"');
                State::Quoted
            }
            (State::QuoteInQuoted, _) => return Err(CsvError::TextAfterQuote { line }),
        };
    }
    if state == State::Quoted {
        return Ok(None);
    }
    fields.push(field);
    Ok(Some(fields))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(text: &str) -> Vec<Result<CsvRecord, CsvError>> {
        CsvReader::new(text.as_bytes()).collect()
    }

    fn fields(text: &str) -> Vec<Vec<String>> {
        read(text).into_iter().map(|r| r.unwrap().fields).collect()
    }

    #[test]
    fn plain_and_quoted_fields() {
        assert_eq!(
            fields("a,\"b,c\",\"d \"\"e\"\"\",\n1,,3,\"\"\n"),
            [vec!["a", "b,c", "d \"e\"", ""], vec!["1", "", "3", ""]]
        );
    }

    #[test]
    fn crlf_bom_and_no_final_newline() {
        assert_eq!(
            fields("\u{feff}x,y\r\n1,2"),
            [vec!["x", "y"], vec!["1", "2"]]
        );
    }

    #[test]
    fn multi_line_field_keeps_start_line() {
        let records: Vec<CsvRecord> = read("h\n\"one\ntwo\nthree\"\nlast\n")
            .into_iter()
            .map(Result::unwrap)
            .collect();
        assert_eq!(records[1].fields, ["one\ntwo\nthree"]);
        assert_eq!(records[1].line, 2);
        assert_eq!(records[2].line, 5);
    }

    #[test]
    fn syntax_errors() {
        assert!(matches!(
            read("a\"b\n")[0],
            Err(CsvError::StrayQuote { line: 1 })
        ));
        assert!(matches!(
            read("\"a\"b\n")[0],
            Err(CsvError::TextAfterQuote { line: 1 })
        ));
        assert!(matches!(
            read("ok\n\"open\n")[1],
            Err(CsvError::UnterminatedQuote { line: 2 })
        ));
        let err = read("a\"b\n").remove(0).unwrap_err();
        assert_eq!(err.to_string(), "line 1: '\"' inside an unquoted field");
        assert!(err.source().is_none());
    }

    #[test]
    fn reading_continues_after_a_syntax_error() {
        let results = read("a\"b\nc,d\n");
        assert!(results[0].is_err());
        assert_eq!(results[1].as_ref().unwrap().fields, ["c", "d"]);
    }

    #[test]
    fn io_error_stops_reading() {
        struct Failing;
        impl io::Read for Failing {
            fn read(&mut self, _: &mut [u8]) -> io::Result<usize> {
                Err(io::Error::other("boom"))
            }
        }
        let mut reader = CsvReader::new(io::BufReader::new(Failing));
        let err = reader.next().unwrap().unwrap_err();
        assert!(err.source().is_some());
        assert!(reader.next().is_none());
    }
}
