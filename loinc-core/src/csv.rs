//! A minimal RFC 4180 CSV reader for LOINC release files, per
//! spec/05-loinc-table.md rules 1-3.

use std::error::Error;
use std::fmt;
use std::io::{self, BufRead, Read};

const RECORD_BYTES: u64 = 1_048_576;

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
    /// The record holds bytes that are not UTF-8.
    InvalidUtf8 {
        /// The line on which the record started.
        line: usize,
    },
    /// The raw record exceeded 1 MiB (spec/05 rule 10).
    RecordTooLarge {
        /// The first physical line of the record.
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
            Self::InvalidUtf8 { line } => write!(f, "line {line}: not valid UTF-8"),
            Self::RecordTooLarge { line } => write!(f, "line {line}: CSV record exceeds 1 MiB"),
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
            | Self::TextAfterQuote { line }
            | Self::RecordTooLarge { line }
            | Self::InvalidUtf8 { line } => Some(*line),
            Self::Io(_) | Self::LineOverflow => None,
        }
    }
}

/// Streams [`CsvRecord`]s from a reader. Quoted fields may contain commas,
/// `""` escapes, and line breaks; a leading UTF-8 byte order mark is
/// skipped; `\n` and `\r\n` line endings are both accepted. Empty lines
/// outside quoted fields are skipped (spec/05 rule 3).
///
/// A raw record larger than 1 MiB, including line endings, ends iteration
/// with [`CsvError::RecordTooLarge`] (spec/05 rule 10).
/// A syntax error gives one error, and reading continues after the end of that
/// record (spec/05 rule 8). A quote that is never closed makes the record run
/// on to the next quote or to the end of the input; compare the error's line
/// with [`CsvReader::last_line`] to see how many lines it took (rule 9).
#[derive(Debug)]
pub struct CsvReader<R> {
    reader: R,
    line: usize,
    last_record_end: usize,
    done: bool,
    buf: Vec<u8>,
}

impl<R: BufRead> CsvReader<R> {
    /// Wrap a buffered reader.
    pub const fn new(reader: R) -> Self {
        Self {
            reader,
            line: 0,
            last_record_end: 0,
            done: false,
            buf: Vec::new(),
        }
    }

    /// The last physical line of the most recent record (1-based, initially 0).
    /// After a record or an error, it is the line that record ended on
    /// (spec/05 rule 9).
    #[must_use]
    pub const fn last_line(&self) -> usize {
        self.last_record_end
    }

    /// Read one physical line into `self.buf`, replacing what it held;
    /// `Ok(false)` at end of input.
    fn read_line(&mut self, remaining: &mut u64, start: usize) -> Result<bool, CsvError> {
        self.buf.clear();
        let n = self
            .reader
            .by_ref()
            .take(remaining.checked_add(1).ok_or(CsvError::LineOverflow)?)
            .read_until(b'\n', &mut self.buf)
            .map_err(CsvError::Io)?;
        if n == 0 {
            return Ok(false);
        }
        self.line = self.line.checked_add(1).ok_or(CsvError::LineOverflow)?;
        *remaining = remaining
            .checked_sub(u64::try_from(n).map_err(|_| CsvError::LineOverflow)?)
            .ok_or(CsvError::RecordTooLarge { line: start })?;
        Ok(true)
    }

    fn read_record(&mut self) -> Result<Option<CsvRecord>, CsvError> {
        // Skip blank lines only at record boundaries, before unquoting
        // would make a single quoted empty field indistinguishable.
        let mut remaining;
        loop {
            remaining = RECORD_BYTES;
            let start = self.line.checked_add(1).ok_or(CsvError::LineOverflow)?;
            if !self.read_line(&mut remaining, start)? {
                return Ok(None);
            }
            if self.line == 1 && self.buf.starts_with(BYTE_ORDER_MARK) {
                self.buf.drain(..BYTE_ORDER_MARK.len());
            }
            if !matches!(self.buf.as_slice(), b"" | b"\n" | b"\r\n") {
                break;
            }
        }
        let line = self.line;
        let mut fields = Vec::new();
        let mut field = String::new();
        let mut state = State::FieldStart;
        // The first thing wrong with the record. The rest of it is then only
        // skipped, still tracking quotes, so that no part of it is read as a
        // row (spec/05 rule 8).
        let mut error = None;
        // A record continues onto the next line while a quoted field is
        // still open at the end of the physical line (spec/05 rule 2).
        loop {
            let start = state;
            if error.is_none() {
                error = match std::str::from_utf8(&self.buf) {
                    Ok(text) => {
                        let (text, ending) = split_line_ending(text);
                        let parsed = parse_chunk(text, line, &mut fields, &mut field, &mut state);
                        if state == State::Quoted {
                            field.push_str(ending);
                        }
                        parsed.err()
                    }
                    Err(_) => Some(CsvError::InvalidUtf8 { line }),
                };
            }
            if error.is_some() {
                state = skip_chunk(&self.buf, start);
            }
            if state != State::Quoted {
                fields.push(field);
                return error.map_or(Ok(Some(CsvRecord { line, fields })), Err);
            }
            if !self.read_line(&mut remaining, line)? {
                return Err(error.unwrap_or(CsvError::UnterminatedQuote { line }));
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
        let result = self.read_record();
        if !matches!(result, Ok(None)) {
            self.last_record_end = self.line;
        }
        match result {
            Ok(Some(record)) => Some(Ok(record)),
            Ok(None) => {
                self.done = true;
                None
            }
            Err(e) => {
                // An I/O error may repeat forever; a syntax error is local
                // to one record, so reading can go on.
                if matches!(
                    e,
                    CsvError::Io(_) | CsvError::LineOverflow | CsvError::RecordTooLarge { .. }
                ) {
                    self.done = true;
                }
                Some(Err(e))
            }
        }
    }
}

/// U+FEFF in UTF-8 (spec/05 rule 1).
const BYTE_ORDER_MARK: &[u8] = b"\xef\xbb\xbf";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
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

/// Cross one physical line of a bad record, keeping only track of whether a
/// quoted field is open. A quote opens a field only at the field's start, and
/// text after a closing quote runs to the next comma.
fn skip_chunk(bytes: &[u8], start: State) -> State {
    bytes.iter().fold(start, |state, byte| match (state, byte) {
        (State::Quoted, b'"') => State::QuoteInQuoted,
        (State::Quoted, _) | (State::FieldStart | State::QuoteInQuoted, b'"') => State::Quoted,
        (_, b',') => State::FieldStart,
        _ => State::Unquoted,
    })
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
    fn record_limit_includes_line_endings_and_continuations() {
        // spec/05 rule 10.
        let exact = "x".repeat(1_048_576);
        assert_eq!(fields(&exact), [vec![exact.clone()]]);
        for input in [
            format!("\n{exact}\nnext"),
            format!("\n\"a\n{exact}\"\nnext"),
        ] {
            let mut rows = CsvReader::new(input.as_bytes());
            let error = rows.next().unwrap().unwrap_err();
            assert_eq!(error.line(), Some(2));
            assert_eq!(error.to_string(), "line 2: CSV record exceeds 1 MiB");
            assert!(rows.next().is_none());
        }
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

    /// Each result as its first field, or as its error text.
    fn outcomes(text: &[u8]) -> Vec<String> {
        CsvReader::new(text)
            .map(|r| r.map_or_else(|e| e.to_string(), |r| r.fields[0].clone()))
            .collect()
    }

    #[test]
    fn a_bad_record_is_skipped_to_its_end() {
        // spec/05 rule 8: a later field that spans lines is still part of
        // the bad record, even where it looks like a row.
        assert_eq!(
            outcomes(b"a\"b,\"x\nfake,row\n\"\"q\"\"\",z\nnext,1\n"),
            ["line 1: '\"' inside an unquoted field", "next"]
        );
        assert_eq!(
            outcomes(b"\"a\"b,\"x\nfake,row\n\"\nnext,1\n"),
            ["line 1: text after a closing '\"'", "next"]
        );
        // The error is on a continuation line.
        assert_eq!(
            outcomes(b"\"a\nb\"c,\"x\nfake,row\"\nnext,1\n"),
            ["line 1: text after a closing '\"'", "next"]
        );
        // The first error is the one reported, at the end of input too.
        assert_eq!(
            outcomes(b"ok\na\"b,\"open\nfake,row\n"),
            ["ok", "line 2: '\"' inside an unquoted field"]
        );
        // A stray quote inside an unquoted field opens nothing.
        assert_eq!(
            outcomes(b"a\"b,c\"d\nnext,1\n"),
            ["line 1: '\"' inside an unquoted field", "next"]
        );
    }

    #[test]
    fn invalid_utf8_is_an_error_for_its_record_only() {
        // spec/05 rule 8. 0xe9 is a Latin-1 e-acute.
        assert_eq!(
            outcomes(b"ok\ncaf\xe9,1\nnext,1\n"),
            ["ok", "line 2: not valid UTF-8", "next"]
        );
        // Inside a quoted field that spans lines, before or after the byte.
        assert_eq!(
            outcomes(b"\"a\ncaf\xe9\nfake,row\",b\nnext,1\n"),
            ["line 1: not valid UTF-8", "next"]
        );
        let err = CsvReader::new(&b"\xff\n"[..]).next().unwrap().unwrap_err();
        assert!(matches!(err, CsvError::InvalidUtf8 { line: 1 }));
        assert!(err.source().is_none());
        // Text outside ASCII is read as it is.
        assert_eq!(outcomes("\u{feff}é\"\nµ\n".as_bytes())[1], "µ");
    }

    #[test]
    fn last_line_shows_how_far_a_record_ran() {
        // spec/05 rule 9.
        let mut reader = CsvReader::new(&b"h\n\"a\nb\"\nx,\"open\none\ntwo\n"[..]);
        assert_eq!(reader.last_line(), 0);
        let mut seen = Vec::new();
        while let Some(result) = reader.next() {
            let line = result.map_or_else(|e| e.line().unwrap(), |r| r.line);
            seen.push((line, reader.last_line()));
        }
        assert_eq!(seen, [(1, 1), (2, 3), (4, 6)]);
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
