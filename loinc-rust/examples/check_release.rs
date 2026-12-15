//! Audit a caller-supplied release (spec/lessons/ferrohealth, T4).
//! cargo run --release --example check_release -- VERSION Loinc.csv [AccessoryFiles]

#![forbid(unsafe_code)]

use loinc_rust::answer_file::{
    ANSWER_LINK_OPTIONAL_COLUMNS, ANSWER_LINK_REQUIRED_COLUMNS, ANSWER_LIST_OPTIONAL_COLUMNS,
    ANSWER_LIST_REQUIRED_COLUMNS,
};
use loinc_rust::csv::{CsvError, CsvReader};
use loinc_rust::part_file::{
    LINK_OPTIONAL_COLUMNS, LINK_REQUIRED_COLUMNS, PART_OPTIONAL_COLUMNS, PART_REQUIRED_COLUMNS,
};
use loinc_rust::{CodeError, FieldError, LoincStore, LoincTableReader, TableError};
use std::collections::{BTreeMap, BTreeSet};
use std::error::Error;
use std::fs::File;
use std::io::{self, BufRead, BufReader, Seek, Write};
use std::path::Path;
use std::process::ExitCode;

type Result<T> = std::result::Result<T, Box<dyn Error>>;

// Group by failure, excluding line numbers and individual codes.
fn cause(error: &TableError) -> String {
    match error {
        TableError::Field { column, error, .. } => {
            let reason = match error {
                FieldError::Code(CodeError::CheckDigitMismatch { .. }) => "check digit mismatch",
                FieldError::Code(_) => "malformed code",
                FieldError::Value(_) => "unknown value",
                FieldError::Empty => "empty value",
                _ => "invalid field",
            };
            format!("{column} {reason}")
        }
        TableError::FieldCount { .. } => "field count".into(),
        TableError::Csv(CsvError::StrayQuote { .. }) => "stray quote".into(),
        TableError::Csv(CsvError::TextAfterQuote { .. }) => "text after quote".into(),
        TableError::Csv(CsvError::UnterminatedQuote { .. }) => "unterminated quote".into(),
        _ => error.to_string(),
    }
}

fn check_table(mut input: impl BufRead + Seek, mut out: impl Write) -> Result<()> {
    let mut codes = BTreeSet::new();
    let mut errors = BTreeMap::<String, usize>::new();
    let mut successes = 0_usize;
    let mut failures = 0_usize;
    for row in LoincTableReader::new(&mut input)? {
        match row {
            Ok(term) => {
                successes = successes.checked_add(1).ok_or("row count overflow")?;
                codes.insert(term.code);
            }
            Err(error) => {
                if failures == 0 {
                    writeln!(out, "first error: {error}")?;
                }
                failures = failures.checked_add(1).ok_or("error count overflow")?;
                let count = errors.entry(cause(&error)).or_default();
                *count = count.checked_add(1).ok_or("error count overflow")?;
            }
        }
    }
    let rows = successes
        .checked_add(failures)
        .ok_or("row count overflow")?;
    writeln!(
        out,
        "rows={rows} successful={successes} errors={failures} distinct={}",
        codes.len()
    )?;
    for (reason, count) in errors {
        writeln!(out, "{reason}: {count}")?;
    }

    // The store stops at the first bad row or duplicate (spec/06 rule 2).
    input.rewind()?;
    let store = LoincStore::from_reader(input)?;
    writeln!(out, "store={}", store.len())?;
    if failures != 0 || store.len() != codes.len() || store.len() != successes {
        return Err("stream and store disagree".into());
    }
    if store.is_empty() {
        return Err("no terms in release".into());
    }
    codes.retain(|code| code.is_published_exception());
    for code in &codes {
        if store.get_str(&code.to_string()).map(|term| term.code) != Some(*code) {
            return Err(format!("exact lookup failed for {code}").into());
        }
    }
    writeln!(out, "verified exceptions={}", codes.len())?;
    Ok(())
}

fn check_header(
    input: impl BufRead,
    file: &str,
    required: &[&str],
    optional: &[&str],
    mut out: impl Write,
) -> Result<()> {
    let header = CsvReader::new(input)
        .next()
        .ok_or(TableError::MissingHeader)??;
    let missing = |name: &&str| !header.fields.iter().any(|field| field.trim() == *name);
    let required = required.iter().copied().filter(missing).collect::<Vec<_>>();
    let optional = optional.iter().copied().filter(missing).collect::<Vec<_>>();
    writeln!(
        out,
        "{file}: missing required={required:?} missing optional={optional:?}"
    )?;
    if !required.is_empty() {
        return Err("missing required columns".into());
    }
    Ok(())
}

fn run() -> Result<()> {
    const USAGE: &str = "usage: check_release VERSION Loinc.csv [AccessoryFiles]";
    let args = std::env::args_os().skip(1).collect::<Vec<_>>();
    let [version, path, rest @ ..] = args.as_slice() else {
        return Err(USAGE.into());
    };
    if rest.len() > 1 || version.to_string_lossy().trim().is_empty() {
        return Err(USAGE.into());
    }
    println!("release={}", version.to_string_lossy());
    let table = check_table(BufReader::new(File::open(path)?), io::stdout().lock());
    let mut failed = false;
    if let Some(dir) = rest.first() {
        for (file, required, optional) in [
            (
                "PartFile/Part.csv",
                PART_REQUIRED_COLUMNS.as_slice(),
                PART_OPTIONAL_COLUMNS.as_slice(),
            ),
            (
                "PartFile/LoincPartLink_Primary.csv",
                &LINK_REQUIRED_COLUMNS,
                &LINK_OPTIONAL_COLUMNS,
            ),
            (
                "AnswerFile/AnswerList.csv",
                &ANSWER_LIST_REQUIRED_COLUMNS,
                &ANSWER_LIST_OPTIONAL_COLUMNS,
            ),
            (
                "AnswerFile/LoincAnswerListLink.csv",
                &ANSWER_LINK_REQUIRED_COLUMNS,
                &ANSWER_LINK_OPTIONAL_COLUMNS,
            ),
        ] {
            let result = File::open(Path::new(dir).join(file))
                .map_err(Into::into)
                .and_then(|f| {
                    check_header(
                        BufReader::new(f),
                        file,
                        required,
                        optional,
                        io::stdout().lock(),
                    )
                });
            if let Err(error) = result {
                eprintln!("{file}: {error}");
                failed = true;
            }
        }
    }
    table?;
    if failed {
        return Err("accessory header check failed".into());
    }
    Ok(())
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    // Hand-written placeholders. This material contains content from LOINC
    // (https://loinc.org). LOINC is copyright © Regenstrief Institute, Inc.
    // and the Logical Observation Identifiers Names and Codes (LOINC) Committee
    // and is available at no cost under the license at https://loinc.org/license.
    // LOINC® is a registered United States trademark of Regenstrief Institute, Inc.
    use super::*;
    use std::io::Cursor;

    const HEADER: &str = "LOINC_NUM,COMPONENT,PROPERTY,TIME_ASPCT,SYSTEM,SCALE_TYP,METHOD_TYP,CLASS,CLASSTYPE,STATUS,LONG_COMMON_NAME\n";
    const ROW: &str = ",A,B,C,D,Qn,,X,1,ACTIVE,Placeholder\n";

    #[test]
    fn verifies_exact_exceptions_and_rejects_duplicates() {
        // spec/06 rule 2 and rule 4
        let mut report = Vec::new();
        let table = format!("{HEADER}11491-6{ROW}11491-8{ROW}");
        check_table(Cursor::new(table), &mut report).unwrap();
        let text = String::from_utf8(report).unwrap();
        assert!(text.contains("store=2\nverified exceptions=1"));

        let duplicate = format!("{HEADER}11491-6{ROW}11491-6{ROW}");
        let error = check_table(Cursor::new(duplicate), io::sink()).unwrap_err();
        assert_eq!(error.to_string(), "line 3: duplicate code 11491-6");
    }

    #[test]
    fn groups_errors_and_counts_later_successes() {
        // spec/05 rule 8, spec/06 rule 2
        let table = format!("{HEADER}8480-5{ROW}8480-3{ROW}short\n8480-6{ROW}");
        let mut report = Vec::new();
        let error = check_table(Cursor::new(table), &mut report).unwrap_err();
        let text = String::from_utf8(report).unwrap();
        assert!(text.starts_with(&format!("first error: {error}\n")));
        assert!(text.contains("rows=4 successful=1 errors=3 distinct=1"));
        assert!(text.contains("LOINC_NUM check digit mismatch: 2"));
        assert!(text.contains("field count: 1"));
    }

    #[test]
    fn missing_optional_columns_are_reported_but_allowed() {
        // spec/07 rule 3
        let mut report = Vec::new();
        let check = |header: &str, out: &mut Vec<u8>| {
            check_header(
                header.as_bytes(),
                "Part.csv",
                &PART_REQUIRED_COLUMNS,
                &PART_OPTIONAL_COLUMNS,
                out,
            )
        };
        check("Status,PartName,PartTypeName,PartNumber", &mut report).unwrap();
        assert!(check("PartName,PartTypeName,PartNumber", &mut report).is_err());
        let text = String::from_utf8(report).unwrap();
        assert!(text.contains("missing optional=[\"PartDisplayName\"]"));
        assert!(text.contains("missing required=[\"Status\"]"));
    }
}
