//! Integration tests: read a hand-written LOINC table and query it.
//!
//! The rows below are a few well-known terms, abridged and hand-typed for
//! testing. This material contains content from LOINC (https://loinc.org).
//! LOINC is copyright © Regenstrief Institute, Inc. and the Logical
//! Observation Identifiers Names and Codes (LOINC) Committee and is available
//! at no cost under the license at https://loinc.org/license. LOINC® is a
//! registered United States trademark of Regenstrief Institute, Inc.

#![forbid(unsafe_code)]
#![expect(
    clippy::expect_used,
    clippy::unwrap_used,
    reason = "test helpers outside #[test] functions may panic on a broken fixture"
)]

mod answer_file;
mod part_file;
mod part_index;
mod search_index;

use loinc_core::FieldError;
use loinc_core::prelude::*;

/// Columns deliberately out of release order, with an extra column, to
/// exercise lookup by header name (spec/05 rule 4).
const TABLE: &str = "\u{feff}\"LOINC_NUM\",\"COMPONENT\",\"PROPERTY\",\"TIME_ASPCT\",\"SYSTEM\",\"SCALE_TYP\",\"METHOD_TYP\",\"CLASS\",\"VersionLastChanged\",\"STATUS\",\"CLASSTYPE\",\"SHORTNAME\",\"LONG_COMMON_NAME\",\"RELATEDNAMES2\",\"EXAMPLE_UCUM_UNITS\",\"ORDER_OBS\",\"DisplayName\"\r
\"8480-6\",\"Intravascular systolic\",\"Pres\",\"Pt\",\"Arterial system\",\"Qn\",\"\",\"BP.ATOM\",\"2.48\",\"ACTIVE\",\"2\",\"BP sys\",\"Systolic blood pressure\",\"Blood pressure; Pressure; Systolic; SBP\",\"mm[Hg]\",\"Observation\",\"BP systolic\"\r
\"8462-4\",\"Intravascular diastolic\",\"Pres\",\"Pt\",\"Arterial system\",\"Qn\",\"\",\"BP.ATOM\",\"2.48\",\"ACTIVE\",\"2\",\"BP dias\",\"Diastolic blood pressure\",\"Blood pressure; Pressure; Diastolic; DBP\",\"mm[Hg]\",\"Observation\",\"BP diastolic\"\r
\"2345-7\",\"Glucose\",\"MCnc\",\"Pt\",\"Ser/Plas\",\"Qn\",\"\",\"CHEM\",\"2.74\",\"ACTIVE\",\"1\",\"Glucose SerPl-mCnc\",\"Glucose [Mass/volume] in Serum or Plasma\",\"Gluc; Glu; Serum, plasma\",\"mg/dL\",\"Both\",\"\"\r
\"718-7\",\"Hemoglobin\",\"MCnc\",\"Pt\",\"Bld\",\"Qn\",\"\",\"HEM/BC\",\"2.73\",\"ACTIVE\",\"1\",\"Hgb Bld-mCnc\",\"Hemoglobin [Mass/volume] in Blood\",\"Haemoglobin; HGB\",\"g/dL\",\"Both\",\"Hemoglobin\"\r
\"8867-4\",\"Heart rate\",\"NRat\",\"Pt\",\"XXX\",\"Qn\",\"\",\"HRTRATE.ATOM\",\"2.48\",\"ACTIVE\",\"2\",\"Heart rate\",\"Heart rate\",\"Pulse; \"\"HR\"\"\",\"{beats}/min\",\"Both\",\"\"\r
\"5792-7\",\"Glucose\",\"MCnc\",\"Pt\",\"Urine\",\"Qn\",\"Test strip\",\"UA\",\"2.73\",\"DISCOURAGED\",\"1\",\"Glucose Ur Strip-mCnc\",\"Glucose [Mass/volume] in Urine by Test strip\",\"\",\"mg/dL\",\"Both\",\"\"\r
\r
";

fn store() -> LoincStore {
    LoincStore::from_reader(TABLE.as_bytes()).expect("fixture loads")
}

#[test]
fn loads_every_row() {
    let store = store();
    assert_eq!(store.len(), 6);
    let codes: Vec<String> = store.iter().map(|t| t.code.to_string()).collect();
    // Numeric code order, not string order (spec/01 rule 6, spec/06 rule 1).
    assert_eq!(
        codes,
        ["718-7", "2345-7", "5792-7", "8462-4", "8480-6", "8867-4"]
    );
}

#[test]
fn reads_each_field() {
    let store = store();
    let t = store.get_str("2345-7").expect("glucose");
    assert!(t.is_active());
    assert_eq!(t.fully_specified_name(), "Glucose:MCnc:Pt:Ser/Plas:Qn");
    assert_eq!(t.class, "CHEM");
    assert_eq!(t.class_type, ClassType::Laboratory);
    assert_eq!(t.status, Status::Active);
    assert_eq!(t.short_name.as_deref(), Some("Glucose SerPl-mCnc"));
    assert_eq!(t.display_name, None);
    assert_eq!(t.consumer_name, None);
    assert_eq!(t.name(), "Glucose [Mass/volume] in Serum or Plasma");
    assert_eq!(t.example_ucum_units.as_deref(), Some("mg/dL"));
    assert_eq!(t.related_names, ["Gluc", "Glu", "Serum, plasma"]);

    let bp = store.get_str("8480-6").expect("systolic");
    assert_eq!(bp.class_type, ClassType::Clinical);
    assert_eq!(bp.name(), "BP systolic");
    assert_eq!(bp.parts.method, None);

    let urine = store.get_str("5792-7").expect("urine glucose");
    assert_eq!(urine.parts.method.as_deref(), Some("Test strip"));
    assert!(!urine.is_active());
    assert!(urine.related_names.is_empty());

    let hr = store.get_str("8867-4").expect("heart rate");
    assert_eq!(hr.related_names, ["Pulse", "\"HR\""]);
}

#[test]
fn search_matches_all_words_case_insensitively() {
    let store = store();
    let codes =
        |q: &str| -> Vec<String> { store.search(q).iter().map(|t| t.code.to_string()).collect() };
    assert_eq!(codes("glucose"), ["2345-7", "5792-7"]);
    assert_eq!(codes("GLUCOSE urine"), ["5792-7"]);
    assert_eq!(codes("blood pressure"), ["8462-4", "8480-6"]);
    assert_eq!(codes("haemoglobin"), ["718-7"]);
    assert_eq!(codes("8480-6"), ["8480-6"]);
    assert!(codes("   ").is_empty());
    assert!(codes("cholesterol").is_empty());
}

#[test]
fn a_filtered_load_keeps_some_terms_and_checks_every_row() {
    // spec/06 rule 7.
    let all = store();
    let load = |keep: fn(&LoincTerm) -> bool| {
        LoincStore::from_reader_filtered(TABLE.as_bytes(), keep).expect("fixture loads")
    };
    assert_eq!(load(|_| true), all);
    assert!(load(|_| false).is_empty());
    let glucose = load(|t| t.parts.component == "Glucose");
    let expected: Vec<&LoincTerm> = all.with_part(Axis::Component, "Glucose");
    assert_eq!(glucose.iter().collect::<Vec<_>>(), expected);

    // Bad rows and duplicates count whether or not either row is kept.
    let row = |class: &str| format!("8480-6,a,b,c,d,Qn,,{class},2,ACTIVE,n\n");
    let keep = |t: &LoincTerm| t.class == "KEEP";
    for (first, second) in [
        ("KEEP", "KEEP"),
        ("KEEP", "DROP"),
        ("DROP", "KEEP"),
        ("DROP", "DROP"),
    ] {
        let text = format!("{HEADER}{}{}", row(first), row(second));
        let err = LoincStore::from_reader_filtered(text.as_bytes(), keep).unwrap_err();
        assert_eq!(err.to_string(), "line 3: duplicate code 8480-6");
    }
    let text = format!("{HEADER}bad,a,b,c,d,Qn,,DROP,2,ACTIVE,n\n");
    assert!(LoincStore::from_reader_filtered(text.as_bytes(), keep).is_err());
}

#[test]
fn filters_by_axis_and_class() {
    let store = store();
    let codes = |terms: Vec<&LoincTerm>| -> Vec<String> {
        terms.iter().map(|t| t.code.to_string()).collect()
    };
    assert_eq!(codes(store.with_part(Axis::System, "bld")), ["718-7"]);
    assert_eq!(
        codes(store.with_part(Axis::Property, "Pres")),
        ["8462-4", "8480-6"]
    );
    assert_eq!(
        codes(store.with_part(Axis::Method, "test strip")),
        ["5792-7"]
    );
    assert_eq!(store.with_part(Axis::Method, "").len(), 5);
    assert_eq!(store.with_part(Axis::Scale, "Qn").len(), 6);
    assert_eq!(codes(store.in_class("chem")), ["2345-7"]);
    assert!(store.get_str("8480-5").is_none());
    assert!(store.get(LoincCode::from_item(1).unwrap()).is_none());
}

#[test]
fn store_collects_and_replaces() {
    let terms: Vec<LoincTerm> = store().iter().cloned().collect();
    let mut rebuilt: LoincStore = terms.iter().cloned().collect();
    assert_eq!(rebuilt, store());
    let mut changed = terms[0].clone();
    changed.class = "OTHER".to_owned();
    assert_eq!(rebuilt.insert(changed), Some(terms[0].clone()));
    assert!(!rebuilt.is_empty());
    assert!(LoincStore::new().is_empty());
}

const HEADER: &str = "LOINC_NUM,COMPONENT,PROPERTY,TIME_ASPCT,SYSTEM,SCALE_TYP,METHOD_TYP,CLASS,CLASSTYPE,STATUS,LONG_COMMON_NAME\n";

fn first_error(rows: &str) -> TableError {
    let text = format!("{HEADER}{rows}");
    LoincStore::from_reader(text.as_bytes()).unwrap_err()
}

#[test]
fn row_errors_name_line_and_column() {
    match first_error("8480-5,a,b,c,d,Qn,,X,2,ACTIVE,n\n") {
        TableError::Field {
            line: 2,
            column: "LOINC_NUM",
            error:
                FieldError::Code(CodeError::CheckDigitMismatch {
                    expected: 6,
                    found: 5,
                }),
        } => {}
        other => panic!("{other:?}"),
    }
    let scale_err = first_error("8480-6,a,b,c,d,Quantity,,X,2,ACTIVE,n\n");
    assert_eq!(
        scale_err.to_string(),
        "line 2: SCALE_TYP: unknown scale \"Quantity\""
    );
    match scale_err {
        TableError::Field {
            column: "SCALE_TYP",
            error: FieldError::Value(_),
            ..
        } => {}
        other => panic!("{other:?}"),
    }
    match first_error("8480-6,a,b,c,d,Qn,,X,9,ACTIVE,n\n") {
        TableError::Field {
            column: "CLASSTYPE",
            ..
        } => {}
        other => panic!("{other:?}"),
    }
    match first_error("8480-6,a,b,c,d,Qn,,X,2,RETIRED,n\n") {
        TableError::Field {
            column: "STATUS", ..
        } => {}
        other => panic!("{other:?}"),
    }
    let err = first_error("8480-6, ,b,c,d,Qn,,X,2,ACTIVE,n\n");
    assert_eq!(
        err.to_string(),
        "line 2: COMPONENT: required value is empty"
    );
    let err = first_error("8480-6,a,b\n");
    assert_eq!(err.to_string(), "line 2: 3 fields, expected 11");
    let err = first_error("8480-6,a,b,c,d,Qn,,X,2,ACTIVE,n\n8480-6,a,b,c,d,Qn,,X,2,ACTIVE,n\n");
    assert_eq!(err.to_string(), "line 3: duplicate code 8480-6");
    let err = first_error("\"8480-6,a\n");
    assert_eq!(err.to_string(), "line 2: quoted field is never closed");
    assert!(std::error::Error::source(&err).is_some());
}

#[test]
fn blank_lines_before_header_and_quoted_empty_record() {
    // spec/05 rule 3 and rule 8
    let text = format!(
        "\u{feff}\r\n\n{EXCEPTION_HEADER}\n\"\"\n{}",
        exception_row("718-7")
    );
    let mut reader = LoincTableReader::new(text.as_bytes()).unwrap();
    assert_eq!(reader.line(), 3);
    assert!(matches!(
        reader.next(),
        Some(Err(TableError::FieldCount {
            line: 5,
            found: 1,
            ..
        }))
    ));
    assert_eq!(reader.next().unwrap().unwrap().code.to_string(), "718-7");
    assert_eq!(reader.line(), 6);
    assert!(matches!(
        LoincTableReader::new(&b"\r\n\n"[..]),
        Err(TableError::MissingHeader)
    ));
}

#[test]
fn header_errors() {
    let missing_header = LoincTableReader::new(&b""[..]).unwrap_err();
    assert!(matches!(missing_header, TableError::MissingHeader));
    assert_eq!(missing_header.to_string(), "there is no header row");
    assert!(std::error::Error::source(&missing_header).is_none());
    match LoincTableReader::new(&b"LOINC_NUM,COMPONENT\n"[..]) {
        Err(e @ TableError::MissingColumn { name: "PROPERTY" }) => {
            assert_eq!(e.to_string(), "the header has no PROPERTY column");
        }
        other => panic!("{other:?}"),
    }
}

#[test]
fn a_repeated_header_column_is_an_error_only_if_it_is_used() {
    // spec/05 rule 4.
    for (column, extra) in [
        ("COMPONENT", " COMPONENT "),
        ("SHORTNAME", "SHORTNAME,SHORTNAME"),
    ] {
        let text = HEADER.replace('\n', &format!(",{extra}\n"));
        let err = LoincTableReader::new(text.as_bytes()).unwrap_err();
        assert!(matches!(err, TableError::DuplicateColumn { name } if name == column));
        assert_eq!(
            err.to_string(),
            format!("the header has more than one {column} column")
        );
    }
    let text = HEADER.replace('\n', ",Other,Other\n");
    assert!(LoincTableReader::new(text.as_bytes()).is_ok());
}

#[test]
fn a_bad_row_never_yields_text_from_inside_a_field_as_a_term() {
    // spec/05 rule 8.
    let good = "8480-6,a,b,c,d,Qn,,X,2,ACTIVE,n\n";
    let text = format!("{HEADER}718-7,a\"b,\"x\n2345-7,a,b,c,d,Qn,,X,2,ACTIVE,n\n\",z\n{good}");
    let results: Vec<_> = LoincTableReader::new(text.as_bytes()).unwrap().collect();
    assert_eq!(results.len(), 2, "one error, then the next row");
    assert_eq!(
        results[0].as_ref().unwrap_err().to_string(),
        "line 2: '\"' inside an unquoted field"
    );
    assert_eq!(results[1].as_ref().unwrap().code.to_string(), "8480-6");
}

#[test]
fn invalid_utf8_is_a_row_error_with_a_line() {
    // spec/05 rule 8.
    let mut bytes = format!("{HEADER}718-7,caf").into_bytes();
    bytes.extend_from_slice(b"\xe9,b,c,d,Qn,,X,2,ACTIVE,n\n");
    bytes.extend_from_slice(b"8480-6,a,b,c,d,Qn,,X,2,ACTIVE,n\n");
    let mut reader = LoincTableReader::new(bytes.as_slice()).unwrap();
    let err = reader.next().unwrap().unwrap_err();
    assert_eq!(err.to_string(), "line 2: not valid UTF-8");
    assert_eq!(reader.line(), 2);
    assert_eq!(reader.next().unwrap().unwrap().code.to_string(), "8480-6");
    assert!(reader.next().is_none());
}

#[test]
fn last_line_shows_the_rows_an_unclosed_quote_took_in() {
    // spec/05 rule 9.
    let good = "8480-6,a,b,c,d,Qn,,X,2,ACTIVE,n\n";
    let text = format!("{HEADER}718-7,\"a,b,c,d,Qn,,X,2,ACTIVE,n\n{good}{good}");
    let mut reader = LoincTableReader::new(text.as_bytes()).unwrap();
    assert_eq!((reader.line(), reader.last_line()), (1, 1));
    let err = reader.next().unwrap().unwrap_err();
    assert_eq!(err.to_string(), "line 2: quoted field is never closed");
    assert_eq!((reader.line(), reader.last_line()), (2, 4));
    assert!(reader.next().is_none());
}

#[test]
fn field_errors_lead_to_their_cause() {
    use std::error::Error;
    let cause = |row: &str| {
        let err = first_error(row);
        let field = err.source().expect("a field error");
        field.source().map(ToString::to_string)
    };
    assert_eq!(
        cause("8480-5,a,b,c,d,Qn,,X,2,ACTIVE,n\n").as_deref(),
        Some("LOINC check digit is 5, expected 6")
    );
    assert_eq!(
        cause("8480-6,a,b,c,d,Quantity,,X,2,ACTIVE,n\n").as_deref(),
        Some("unknown scale \"Quantity\"")
    );
    assert_eq!(cause("8480-6,,b,c,d,Qn,,X,2,ACTIVE,n\n"), None);
}

#[test]
fn the_license_texts_are_in_the_crate() {
    // spec/12 rule 5.
    for file in ["LICENSE-MIT", "LICENSE-APACHE"] {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(file);
        assert!(path.is_file(), "{file}");
    }
}

#[test]
fn has_no_dependencies() {
    // CLAUDE.md rule 2: zero external dependencies, dev-dependencies included.
    let original = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("Cargo.toml.orig");
    let manifest = if original.is_file() {
        std::fs::read_to_string(original).expect("packaged source manifest")
    } else {
        include_str!("../Cargo.toml").to_owned()
    };
    let dependencies: Vec<&str> = manifest
        .split("[dependencies]")
        .nth(1)
        .expect("a [dependencies] table")
        .lines()
        .map(str::trim)
        .take_while(|l| !l.starts_with('['))
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .collect();
    assert!(dependencies.is_empty(), "{dependencies:?}");
    assert!(!manifest.contains("dev-dependencies]"));
    assert!(!manifest.contains("build-dependencies]"));
}

#[test]
fn reader_continues_past_bad_rows() {
    let text = format!(
        "{HEADER}bad,a,b,c,d,Qn,,X,2,ACTIVE,n\n718-7,a,b,c,d,Qn,,X,1,ACTIVE,n\na\"b\n8480-6,a,b,c,d,Qn,,X,2,ACTIVE,n\n"
    );
    let mut reader = LoincTableReader::new(text.as_bytes()).unwrap();
    assert!(reader.next().unwrap().is_err());
    assert_eq!(reader.line(), 2);
    assert_eq!(reader.next().unwrap().unwrap().code.to_string(), "718-7");
    assert_eq!(reader.line(), 3);
    assert!(matches!(
        reader.next(),
        Some(Err(TableError::Csv(
            loinc_core::csv::CsvError::StrayQuote { line: 4 }
        )))
    ));
    assert_eq!(reader.line(), 4);
    assert_eq!(reader.next().unwrap().unwrap().code.to_string(), "8480-6");
    assert_eq!(reader.line(), 5);
    assert!(reader.next().is_none());

    struct HeaderThenIoError {
        data: std::io::Cursor<Vec<u8>>,
    }
    impl std::io::Read for HeaderThenIoError {
        fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
            let n = self.data.read(buf)?;
            if n == 0 {
                Err(std::io::Error::other("io failure"))
            } else {
                Ok(n)
            }
        }
    }
    let mut reader = LoincTableReader::new(std::io::BufReader::new(HeaderThenIoError {
        data: std::io::Cursor::new(format!("\n{HEADER}").into_bytes()),
    }))
    .unwrap();
    assert_eq!(reader.line(), 2);
    assert!(matches!(reader.next(), Some(Err(TableError::Csv(_)))));
    assert_eq!(reader.line(), 2);
    assert!(reader.next().is_none());
}

/// Required columns only, for the published-exception tests. The row
/// values other than the code are placeholders, not the real term.
const EXCEPTION_HEADER: &str = "LOINC_NUM,COMPONENT,PROPERTY,TIME_ASPCT,SYSTEM,SCALE_TYP,METHOD_TYP,CLASS,CLASSTYPE,STATUS,LONG_COMMON_NAME\n";

fn exception_row(code: &str) -> String {
    format!("{code},Placeholder,Prid,Pt,XXX,Nom,,CHEM,1,ACTIVE,Placeholder term {code}\n")
}

#[test]
fn published_exception_loads_and_looks_up_by_its_spelling() {
    // spec/01 rule 7, spec/05 rule 7, spec/06 rule 4.
    let table = format!(
        "{EXCEPTION_HEADER}{}{}",
        exception_row("11491-6"),
        exception_row("2345-7")
    );
    let store = LoincStore::from_reader(table.as_bytes()).expect("exception loads");
    assert_eq!(store.len(), 2);
    let term = store.get_str("11491-6").expect("published spelling");
    assert_eq!(term.code.to_string(), "11491-6");
    assert!(term.code.is_published_exception());
    // The computed spelling is a different code and must not alias.
    assert!(store.get_str("11491-8").is_none());
    assert_eq!(store.search("11491-6").len(), 1);
    assert!(store.search("11491-8").is_empty());
}

#[test]
fn published_exception_and_computed_spelling_are_distinct_keys() {
    // spec/01 rules 6 and 7: same item number, ordered by check digit.
    let table = format!(
        "{EXCEPTION_HEADER}{}{}",
        exception_row("11491-8"),
        exception_row("11491-6")
    );
    let store = LoincStore::from_reader(table.as_bytes()).expect("both load");
    let codes: Vec<String> = store.iter().map(|t| t.code.to_string()).collect();
    assert_eq!(codes, ["11491-6", "11491-8"]);
}

#[test]
fn unlisted_check_digit_mismatch_is_a_row_error() {
    // spec/05 rule 7: only listed exceptions are accepted.
    let table = format!("{EXCEPTION_HEADER}{}", exception_row("8480-5"));
    match LoincStore::from_reader(table.as_bytes()) {
        Err(TableError::Field {
            line: 2,
            column: "LOINC_NUM",
            error:
                FieldError::Code(CodeError::CheckDigitMismatch {
                    expected: 6,
                    found: 5,
                }),
        }) => {}
        other => panic!("expected a LOINC_NUM mismatch on line 2, got {other:?}"),
    }
}

#[test]
fn duplicate_published_exception_is_an_error_at_the_second_row() {
    let table = format!(
        "{EXCEPTION_HEADER}{}{}",
        exception_row("11491-6"),
        exception_row("11491-6")
    );
    match LoincStore::from_reader(table.as_bytes()) {
        Err(TableError::DuplicateCode { line: 3, code }) => {
            assert_eq!(code.to_string(), "11491-6");
        }
        other => panic!("expected a duplicate on line 3, got {other:?}"),
    }
}

#[test]
fn reads_semi_quantitative_and_variable_scales() {
    // spec/03 rule 3: SemiQn and * are valid SCALE_TYP values.
    let table = format!(
        "{EXCEPTION_HEADER}\
         8480-6,Placeholder A,Titr,Pt,Ser,SemiQn,,SERO,1,ACTIVE,Placeholder SemiQn\n\
         8462-4,Placeholder B,Type,Pt,Measurement,*,,OB.US,2,ACTIVE,Placeholder *\n"
    );
    let store = LoincStore::from_reader(table.as_bytes()).unwrap();
    let semi = store.get_str("8480-6").unwrap();
    assert_eq!(semi.parts.scale, Scale::SemiQuantitative);
    assert_eq!(
        Parts::parse_fully_specified_name(&semi.fully_specified_name()).unwrap(),
        semi.parts
    );
    let variable = store.get_str("8462-4").unwrap();
    assert_eq!(variable.parts.scale, Scale::Variable);
    assert_eq!(
        Parts::parse_fully_specified_name(&variable.fully_specified_name()).unwrap(),
        variable.parts
    );
}

#[test]
fn a_limited_load_matches_the_full_query_in_code_order() {
    // spec/06 rules 1, 3 and 7.
    let all = store();
    for limit in [0, 1, 2, usize::MAX] {
        let count = if limit == 0 { usize::MAX } else { limit };
        let filtered =
            LoincStore::from_reader_filtered_limit(TABLE.as_bytes(), limit, |t| t.is_active())
                .unwrap();
        assert_eq!(
            filtered.iter().collect::<Vec<_>>(),
            all.iter()
                .filter(|t| t.is_active())
                .take(count)
                .collect::<Vec<_>>()
        );
        for query in [
            "",
            "haemoglobin",
            "BLood pressure",
            "glucose urine",
            "8480-6",
        ] {
            let found = LoincStore::from_reader_search(TABLE.as_bytes(), query, limit).unwrap();
            assert_eq!(
                found.iter().collect::<Vec<_>>(),
                all.search(query)
                    .into_iter()
                    .take(count)
                    .collect::<Vec<_>>()
            );
        }
    }
}
