//! Audit a caller-supplied release (spec/lessons/ferrohealth, T4).
//! cargo run --release --example check_release -- VERSION Loinc.csv [AccessoryFiles]

#![forbid(unsafe_code)]

use loinc_core::answer_file::{
    ANSWER_LINK_OPTIONAL_COLUMNS, ANSWER_LINK_REQUIRED_COLUMNS, ANSWER_LIST_OPTIONAL_COLUMNS,
    ANSWER_LIST_REQUIRED_COLUMNS,
};
use loinc_core::csv::{CsvError, CsvReader};
use loinc_core::part_file::{
    LINK_OPTIONAL_COLUMNS, LINK_REQUIRED_COLUMNS, PART_OPTIONAL_COLUMNS, PART_REQUIRED_COLUMNS,
};
use loinc_core::{
    AnswerIndex, CodeError, FieldError, LoincStore, LoincTableReader, PartIndex, TableError,
};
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
        TableError::Csv(CsvError::InvalidUtf8 { .. }) => "invalid UTF-8".into(),
        _ => error.to_string(),
    }
}

fn check_table(mut input: impl BufRead + Seek, mut out: impl Write) -> Result<()> {
    let mut codes = BTreeSet::new();
    let mut errors = BTreeMap::<String, usize>::new();
    let mut successes = 0_usize;
    let mut failures = 0_usize;
    // Lines after the first of each bad row: more than a few suggest a quote
    // that was never closed and took good rows with it (spec/05 rule 9).
    let mut taken_in = 0_usize;
    let mut reader = LoincTableReader::new(&mut input)?;
    while let Some(row) = reader.next() {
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
                let extra = reader
                    .last_line()
                    .checked_sub(reader.line())
                    .ok_or("a row ended before it started")?;
                taken_in = taken_in.checked_add(extra).ok_or("line count overflow")?;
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
    if taken_in != 0 {
        writeln!(out, "further lines inside bad rows: {taken_in}")?;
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
    let trimmed = header.fields.iter().map(|f| f.trim()).collect::<Vec<_>>();
    let missing = |name: &&str| !trimmed.contains(name);
    let required_missing = required.iter().copied().filter(missing).collect::<Vec<_>>();
    let optional_missing = optional.iter().copied().filter(missing).collect::<Vec<_>>();
    let extra = trimmed
        .iter()
        .copied()
        .filter(|name| !name.is_empty() && !required.contains(name) && !optional.contains(name))
        .collect::<Vec<_>>();
    writeln!(
        out,
        "{file}: missing required={required_missing:?} missing optional={optional_missing:?} extra={extra:?}"
    )?;
    if !required_missing.is_empty() {
        return Err("missing required columns".into());
    }
    Ok(())
}

fn check_accessory_indexes(dir: &Path, mut out: impl Write) -> Result<()> {
    let parts = PartIndex::from_readers(
        BufReader::new(File::open(dir.join("PartFile/Part.csv"))?),
        BufReader::new(File::open(dir.join("PartFile/LoincPartLink_Primary.csv"))?),
    )?;
    writeln!(out, "part_index={}", parts.len())?;
    let answers = AnswerIndex::from_readers(
        BufReader::new(File::open(dir.join("AnswerFile/AnswerList.csv"))?),
        BufReader::new(File::open(dir.join("AnswerFile/LoincAnswerListLink.csv"))?),
    )?;
    writeln!(out, "answer_index={}", answers.len())?;
    Ok(())
}

fn run_with_args<I, S>(args: I, mut out: impl Write, mut err: impl Write) -> Result<()>
where
    I: IntoIterator<Item = S>,
    S: AsRef<std::ffi::OsStr>,
{
    const USAGE: &str = "usage: check_release VERSION Loinc.csv [AccessoryFiles]";
    let args: Vec<std::ffi::OsString> = args
        .into_iter()
        .map(|s| s.as_ref().to_os_string())
        .collect();
    let [version, path, rest @ ..] = args.as_slice() else {
        return Err(USAGE.into());
    };
    if rest.len() > 1 || version.to_string_lossy().trim().is_empty() {
        return Err(USAGE.into());
    }
    writeln!(out, "release={}", version.to_string_lossy())?;
    let table = check_table(BufReader::new(File::open(path)?), &mut out);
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
                .and_then(|f| check_header(BufReader::new(f), file, required, optional, &mut out));
            if let Err(error) = result {
                writeln!(err, "{file}: {error}")?;
                failed = true;
            }
        }
        if !failed && let Err(error) = check_accessory_indexes(Path::new(dir), &mut out) {
            writeln!(err, "accessory indexes: {error}")?;
            failed = true;
        }
    }
    table?;
    if failed {
        return Err("accessory check failed".into());
    }
    Ok(())
}

fn run() -> Result<()> {
    run_with_args(
        std::env::args_os().skip(1),
        io::stdout().lock(),
        io::stderr().lock(),
    )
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
    fn counts_the_lines_an_unclosed_quote_took_in() {
        // spec/05 rule 9
        let table = format!("{HEADER}8480-6,\"A\n8462-4{ROW}718-7{ROW}");
        let mut report = Vec::new();
        check_table(Cursor::new(table), &mut report).unwrap_err();
        let text = String::from_utf8(report).unwrap();
        assert!(text.contains("rows=1 successful=0 errors=1"));
        assert!(text.contains("further lines inside bad rows: 2"));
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
        check("Extra,Status,PartName,PartTypeName,PartNumber", &mut report).unwrap();
        assert!(check("PartName,PartTypeName,PartNumber", &mut report).is_err());
        let text = String::from_utf8(report).unwrap();
        assert!(text.contains("missing optional=[\"PartDisplayName\"]"));
        assert!(text.contains("extra=[\"Extra\"]"));
        assert!(text.contains("missing required=[\"Status\"]"));
    }

    #[test]
    fn classifies_every_error_cause() {
        use loinc_core::{CodePrefix, LoincTableReader};

        let parse_err = |row: &str| {
            let data = format!("{HEADER}{row}");
            LoincTableReader::new(data.as_bytes())
                .unwrap()
                .next()
                .unwrap()
                .unwrap_err()
        };
        assert_eq!(
            cause(&parse_err(&format!("8480-5{ROW}"))),
            "LOINC_NUM check digit mismatch"
        );
        assert_eq!(
            cause(&parse_err(&format!("8480{ROW}"))),
            "LOINC_NUM malformed code"
        );
        assert_eq!(
            cause(&parse_err(
                "8480-6,A,B,C,D,Quantity,,X,1,ACTIVE,Placeholder\n"
            )),
            "SCALE_TYP unknown value"
        );
        assert_eq!(
            cause(&parse_err("8480-6,,B,C,D,Qn,,X,1,ACTIVE,Placeholder\n")),
            "COMPONENT empty value"
        );
        assert_eq!(
            cause(&TableError::Field {
                line: 2,
                column: "PartNumber",
                error: FieldError::WrongPrefix {
                    expected: CodePrefix::Part,
                    found: CodePrefix::Answer,
                },
            }),
            "PartNumber invalid field"
        );
        assert_eq!(cause(&parse_err("8480-6,A\n")), "field count");
        assert_eq!(cause(&parse_err("8480-6,A\"B\n")), "stray quote");
        assert_eq!(cause(&parse_err("\"8480-6\"x\n")), "text after quote");
        assert_eq!(cause(&parse_err("\"8480-6\n")), "unterminated quote");
        assert_eq!(cause(&TableError::MissingHeader), "there is no header row");
        assert_eq!(
            cause(&TableError::Csv(CsvError::InvalidUtf8 { line: 2 })),
            "invalid UTF-8"
        );
    }

    #[test]
    fn rejects_empty_release_and_bad_cli_args() {
        let err = check_table(Cursor::new(HEADER), io::sink()).unwrap_err();
        assert_eq!(err.to_string(), "no terms in release");

        for args in [
            Vec::<&str>::new(),
            vec!["2.83"],
            vec!["   ", "Loinc.csv"],
            vec!["2.83", "Loinc.csv", "AccessoryFiles", "extra"],
        ] {
            let err = run_with_args(args, io::sink(), io::sink()).unwrap_err();
            assert!(err.to_string().contains("usage: check_release"));
        }
    }

    #[test]
    fn audits_release_and_accessory_directory_end_to_end() {
        let root =
            std::env::temp_dir().join(format!("loinc-rust-check-release-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let loinc_path = root.join("Loinc.csv");
        let acc = root.join("AccessoryFiles");
        let part_dir = acc.join("PartFile");
        let answer_dir = acc.join("AnswerFile");
        std::fs::create_dir_all(&part_dir).unwrap();
        std::fs::create_dir_all(&answer_dir).unwrap();

        std::fs::write(&loinc_path, format!("{HEADER}8480-6{ROW}")).unwrap();
        std::fs::write(
            part_dir.join("Part.csv"),
            "PartNumber,PartTypeName,PartName,PartDisplayName,Status\n\
             LP14635-4,COMPONENT,Glucose,Glucose,ACTIVE\n",
        )
        .unwrap();
        std::fs::write(
            part_dir.join("LoincPartLink_Primary.csv"),
            "LoincNumber,PartNumber,PartTypeName,LinkTypeName,Property\n\
             8480-6,LP14635-4,COMPONENT,Primary,http://loinc.org/property/COMPONENT\n",
        )
        .unwrap();
        std::fs::write(
            answer_dir.join("AnswerList.csv"),
            "AnswerListId,AnswerListName,ExtDefinedYN,AnswerStringId,SequenceNumber,DisplayText\n\
             LL360-9,Pos|Neg,N,LA6576-8,1,Positive\n",
        )
        .unwrap();
        std::fs::write(
            answer_dir.join("LoincAnswerListLink.csv"),
            "LoincNumber,AnswerListId,AnswerListLinkType\n\
             8480-6,LL360-9,NORMATIVE\n",
        )
        .unwrap();

        let mut out = Vec::new();
        let mut err = Vec::new();
        run_with_args(
            [
                std::ffi::OsStr::new("2.83-test"),
                loinc_path.as_os_str(),
                acc.as_os_str(),
            ],
            &mut out,
            &mut err,
        )
        .unwrap();
        let out_text = String::from_utf8(out).unwrap();
        assert!(out_text.contains("release=2.83-test"));
        assert!(out_text.contains("store=1"));
        assert!(out_text.contains("part_index=1"));
        assert!(out_text.contains("answer_index=1"));
        assert!(err.is_empty());

        // An index error in an accessory file fails the run and reports on `err`.
        std::fs::write(
            part_dir.join("LoincPartLink_Primary.csv"),
            "LoincNumber,PartNumber,PartTypeName,LinkTypeName,Property\n\
             8480-6,LP9999-9,COMPONENT,Primary,http://loinc.org/property/COMPONENT\n",
        )
        .unwrap();
        let mut out = Vec::new();
        let mut err = Vec::new();
        let failure = run_with_args(
            [
                std::ffi::OsStr::new("2.83-test"),
                loinc_path.as_os_str(),
                acc.as_os_str(),
            ],
            &mut out,
            &mut err,
        )
        .unwrap_err();
        assert_eq!(failure.to_string(), "accessory check failed");
        assert!(
            String::from_utf8(err)
                .unwrap()
                .contains("accessory indexes:")
        );

        // A missing required column in an accessory file reports a header failure.
        std::fs::write(part_dir.join("Part.csv"), "PartNumber,PartName\n").unwrap();
        let mut out = Vec::new();
        let mut err = Vec::new();
        let failure = run_with_args(
            [
                std::ffi::OsStr::new("2.83-test"),
                loinc_path.as_os_str(),
                acc.as_os_str(),
            ],
            &mut out,
            &mut err,
        )
        .unwrap_err();
        assert_eq!(failure.to_string(), "accessory check failed");
        assert!(
            String::from_utf8(err)
                .unwrap()
                .contains("PartFile/Part.csv:")
        );

        std::fs::remove_dir_all(&root).unwrap();
    }
}
