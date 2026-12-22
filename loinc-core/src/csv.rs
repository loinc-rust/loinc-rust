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

impl CsvError {
    /// The starting line of the offending record, when the error is tied to one.
    pub(crate) const fn line(&self) -> Option<usize> {
        match self {
            Self::UnterminatedQuote { line }
            | Self::StrayQuote { line }
            | Self::TextAfterQuote { line } => Some(*line),
            Self::Io(_) | Self::LineOverflow => None,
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
    buf: String,
}

impl<R: BufRead> CsvReader<R> {
    /// Wrap a buffered reader.
    pub const fn new(reader: R) -> Self {
        Self {
            reader,
            line: 0,
            done: false,
            buf: String::new(),
        }
    }

    /// Read one physical line into `self.buf`; `Ok(false)` at end of input.
    fn read_line(&mut self) -> Result<bool, CsvError> {
        let n = self.reader.read_line(&mut self.buf).map_err(CsvError::Io)?;
        if n == 0 {
            return Ok(false);
        }
        self.line = self.line.checked_add(1).ok_or(CsvError::LineOverflow)?;
        Ok(true)
    }

    fn read_record(&mut self) -> Result<Option<CsvRecord>, CsvError> {
        self.buf.clear();
        // Skip blank lines only at record boundaries, before unquoting
        // would make a single quoted empty field indistinguishable.
        loop {
            if !self.read_line()? {
                return Ok(None);
            }
            if self.line == 1 && self.buf.starts_with('\u{feff}') {
                self.buf.remove(0);
            }
            if !matches!(self.buf.as_str(), "" | "\n" | "\r\n") {
                break;
            }
            self.buf.clear();
        }
        let line = self.line;
        let mut fields = Vec::new();
        let mut field = String::new();
        let mut state = State::FieldStart;
        // A record continues onto the next line while a quoted field is
        // still open at the end of the physical line (spec/05 rule 2).
        loop {
            let (text, ending) = split_line_ending(&self.buf);
            parse_chunk(text, line, &mut fields, &mut field, &mut state)?;
            if state != State::Quoted {
                fields.push(field);
                return Ok(Some(CsvRecord { line, fields }));
            }
            field.push_str(ending);
            self.buf.clear();
            if !self.read_line()? {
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

/// Split one physical line into its body and trailing `\r\n`, `\n`, or `""`.
fn split_line_ending(s: &str) -> (&str, &str) {
    if let Some(body) = s.strip_suffix("\r\n") {
        (body, "\r\n")
    } else if let Some(body) = s.strip_suffix('\n') {
        (body, "\n")
    } else {
        (s, "")
    }
}

/// Advance CSV parsing across one physical line body without a trailing line break.
fn parse_chunk(
    text: &str,
    line: usize,
    fields: &mut Vec<String>,
    field: &mut String,
    state: &mut State,
) -> Result<(), CsvError> {
    for c in text.chars() {
        *state = match (*state, c) {
            (State::FieldStart | State::Unquoted | State::QuoteInQuoted, ',') => {
                fields.push(std::mem::take(field));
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
    Ok(())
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

        // Mixed line endings inside one quoted field and continuation in a second field.
        let mixed = fields("h\r\n\"one\r\ntwo\nthree\",tail\r\nfirst,\"two\nthree\"\n");
        assert_eq!(mixed[1], ["one\r\ntwo\nthree", "tail"]);
        assert_eq!(mixed[2], ["first", "two\nthree"]);

        // Long multi-line field: exact line tracking and linear progress.
        let mut long = String::from("h\n\"");
        for i in 0..2_000 {
            if i > 0 {
                long.push('\n');
            }
            long.push_str("line");
        }
        long.push_str("\"\nafter\n");
        let records: Vec<CsvRecord> = read(&long).into_iter().map(Result::unwrap).collect();
        assert_eq!(records.len(), 3);
        assert_eq!(records[1].line, 2);
        assert_eq!(records[2].line, 2_002);
        assert_eq!(records[2].fields, ["after"]);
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
        assert!(matches!(
            read("ok\n\"open")[1],
            Err(CsvError::UnterminatedQuote { line: 2 })
        ));
        let err = read("a\"b\n").remove(0).unwrap_err();
        assert_eq!(err.to_string(), "line 1: '\"' inside an unquoted field");
        assert!(err.source().is_none());
        assert_eq!(
            CsvError::TextAfterQuote { line: 2 }.to_string(),
            "line 2: text after a closing '\"'"
        );
        assert_eq!(
            CsvError::UnterminatedQuote { line: 3 }.to_string(),
            "line 3: quoted field is never closed"
        );
        assert_eq!(
            CsvError::LineOverflow.to_string(),
            "too many lines to count"
        );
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
        assert_eq!(err.to_string(), "I/O error: boom");
        assert!(err.source().is_some());
        assert!(reader.next().is_none());
    }
}
