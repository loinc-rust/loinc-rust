//! Integration tests: read hand-written Part and primary Part link files
//! (spec/07-part-file.md).
//!
//! The rows below are hand-typed for testing, in the shape of the LOINC Part
//! file; the codes and names are illustrative and not checked against a
//! release. This material contains content from LOINC (https://loinc.org).
//! LOINC is copyright © Regenstrief Institute, Inc. and the Logical
//! Observation Identifiers Names and Codes (LOINC) Committee and is available
//! at no cost under the license at https://loinc.org/license. LOINC® is a
//! registered United States trademark of Regenstrief Institute, Inc.

use loinc_core::FieldError;
use loinc_core::prelude::*;

/// Columns out of release order, with an extra column (spec/07 rule 2), a
/// quoted field holding a comma and a quote (spec/07 rule 1), an empty
/// optional value, and a non-axis Part type (spec/07 rule 7).
const PARTS: &str = "\u{feff}\"Status\",\"PartName\",\"Extra\",\"PartNumber\",\"PartDisplayName\",\"PartTypeName\"\r
\"ACTIVE\",\"Glucose\",\"x\",\"LP14635-4\",\"Glucose\",\"COMPONENT\"\r
\"ACTIVE\",\"Ser/Plas\",\"x\",\"LP7576-4\",\"\",\"SYSTEM\"\r
\"ACTIVE\",\"Chemistry, \"\"general\"\"\",\"x\",\"LP7786-9\",\"Chem\",\"CLASS\"\r
\r
";

#[test]
fn reads_parts_by_header_name() {
    let parts: Vec<LoincPart> = PartReader::new(PARTS.as_bytes())
        .unwrap()
        .map(Result::unwrap)
        .collect();
    assert_eq!(parts.len(), 3);
    let glucose = &parts[0];
    assert_eq!(glucose.code.to_string(), "LP14635-4");
    assert_eq!(glucose.code.prefix(), CodePrefix::Part);
    assert_eq!(glucose.part_type, "COMPONENT");
    assert_eq!(glucose.name, "Glucose");
    assert_eq!(glucose.display_name.as_deref(), Some("Glucose"));
    assert_eq!(glucose.status, "ACTIVE");
    // An empty optional value is absent (spec/07 rule 3).
    assert_eq!(parts[1].display_name, None);
    // Quoted commas and quotes survive; a CLASS Part is kept (spec/07 rule 7).
    assert_eq!(parts[2].name, "Chemistry, \"general\"");
    assert_eq!(parts[2].part_type, "CLASS");
}

#[test]
fn accessory_reader_distinguishes_blank_lines_and_empty_fields() {
    // spec/07 rule 1, spec/05 rule 3
    let text = "\nPartNumber,PartTypeName,PartName,Status\n\"\"\n\nLP14635-4,COMPONENT,\"a\n\nb\",ACTIVE\na\"b\nLP7576-4,SYSTEM,Ser/Plas,ACTIVE\n";
    let mut reader = PartReader::new(text.as_bytes()).unwrap();
    assert!(matches!(
        reader.next(),
        Some(Err(TableError::FieldCount {
            line: 3,
            found: 1,
            ..
        }))
    ));
    assert_eq!(reader.line(), 3);
    assert_eq!(reader.next().unwrap().unwrap().name, "a\n\nb");
    assert_eq!(reader.line(), 5);
    assert!(matches!(
        reader.next(),
        Some(Err(TableError::Csv(
            loinc_core::csv::CsvError::StrayQuote { line: 8 }
        )))
    ));
    assert_eq!(reader.line(), 8);
    assert_eq!(reader.next().unwrap().unwrap().code.to_string(), "LP7576-4");
    assert_eq!(reader.line(), 9);

    // An I/O error after the header stops reading without advancing the row line.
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
    let mut io_reader = PartReader::new(std::io::BufReader::new(HeaderThenIoError {
        data: std::io::Cursor::new(b"\nPartNumber,PartTypeName,PartName,Status\n".to_vec()),
    }))
    .unwrap();
    assert_eq!(io_reader.line(), 2);
    assert!(matches!(io_reader.next(), Some(Err(TableError::Csv(_)))));
    assert_eq!(io_reader.line(), 2);
    assert!(io_reader.next().is_none());
}

#[test]
fn missing_part_column_is_an_error() {
    let header = "PartNumber,PartTypeName,PartName\n";
    match PartReader::new(header.as_bytes()) {
        Err(TableError::MissingColumn { name: "Status" }) => {}
        other => panic!("expected a missing Status column, got {other:?}"),
    }
}

#[test]
fn part_number_must_be_an_lp_code_and_reading_continues() {
    // spec/07 rules 1 and 5: an LA code, then a malformed code, then a good row.
    let text = "PartNumber,PartTypeName,PartName,Status\nLA6576-8,COMPONENT,Positive,ACTIVE\nLP14635,COMPONENT,Glucose,ACTIVE\nLP14635-4,COMPONENT,Glucose,ACTIVE\n";
    let results: Vec<Result<LoincPart, TableError>> =
        PartReader::new(text.as_bytes()).unwrap().collect();
    assert_eq!(results.len(), 3);
    match &results[0] {
        Err(
            e @ TableError::Field {
                line: 2,
                column: "PartNumber",
                error:
                    FieldError::WrongPrefix {
                        expected: CodePrefix::Part,
                        found: CodePrefix::Answer,
                    },
            },
        ) => assert_eq!(
            e.to_string(),
            "line 2: PartNumber: expected an LP code, found an LA code"
        ),
        other => panic!("expected a wrong-prefix error on line 2, got {other:?}"),
    }
    assert!(matches!(
        &results[1],
        Err(TableError::Field {
            line: 3,
            column: "PartNumber",
            error: FieldError::Code(CodeError::MissingHyphen),
        })
    ));
    assert_eq!(results[2].as_ref().unwrap().code.to_string(), "LP14635-4");
}

#[test]
fn empty_required_part_value_is_an_error() {
    let text = "PartNumber,PartTypeName,PartName,Status\nLP14635-4,COMPONENT,,ACTIVE\n";
    let result = PartReader::new(text.as_bytes()).unwrap().next().unwrap();
    assert!(matches!(
        result,
        Err(TableError::Field {
            line: 2,
            column: "PartName",
            error: FieldError::Empty,
        })
    ));
}

/// Columns out of release order, without the optional PartCodeSystem.
const LINKS: &str = "\"PartNumber\",\"LoincNumber\",\"LinkTypeName\",\"LongCommonName\",\"Property\",\"PartName\",\"PartTypeName\"
\"LP14635-4\",\"2345-7\",\"Primary\",\"Glucose [Mass/volume] in Serum or Plasma\",\"http://loinc.org/property/COMPONENT\",\"Glucose\",\"COMPONENT\"
\"LP7576-4\",\"2345-7\",\"Primary\",\"Glucose [Mass/volume] in Serum or Plasma\",\"http://loinc.org/property/SYSTEM\",\"Ser/Plas\",\"SYSTEM\"
\"LP14635-4\",\"5792-7\",\"Primary\",\"\",\"http://loinc.org/property/COMPONENT\",\"Glucose\",\"COMPONENT\"
\"LP14635-4\",\"5792-7\",\"Primary\",\"\",\"http://loinc.org/property/COMPONENT\",\"Glucose\",\"COMPONENT\"
\"LP14635-4\",\"11491-6\",\"Primary\",\"\",\"http://loinc.org/property/COMPONENT\",\"Glucose\",\"COMPONENT\"
";

#[test]
fn reads_links_in_file_order_with_repeats() {
    let links: Vec<PartLink> = PartLinkReader::new(LINKS.as_bytes())
        .unwrap()
        .map(Result::unwrap)
        .collect();
    // spec/07 rule 8: file order, repeats kept, both ends distinct.
    assert_eq!(links.len(), 5);
    let first = &links[0];
    assert_eq!(first.term.to_string(), "2345-7");
    assert_eq!(first.part.to_string(), "LP14635-4");
    assert_eq!(first.part_type, "COMPONENT");
    assert_eq!(first.link_type, "Primary");
    assert_eq!(first.property, "http://loinc.org/property/COMPONENT");
    assert_eq!(
        first.term_name.as_deref(),
        Some("Glucose [Mass/volume] in Serum or Plasma")
    );
    assert_eq!(first.part_name.as_deref(), Some("Glucose"));
    // An absent optional column reads as None (spec/07 rule 4).
    assert_eq!(first.part_code_system, None);
    // One term, many Parts; one Part, many terms.
    assert_eq!(links[1].term, first.term);
    assert_ne!(links[1].part, first.part);
    assert_eq!(links[2], links[3]);
    // spec/07 rule 6: a published invalid-check-digit term code is accepted.
    assert_eq!(links[4].term.to_string(), "11491-6");
    assert!(links[4].term.is_published_exception());
}

#[test]
fn link_errors_name_line_and_column() {
    let header = "LoincNumber,PartNumber,PartTypeName,LinkTypeName,Property\n";
    let text = format!(
        "{header}8480-5,LP14635-4,COMPONENT,Primary,COMPONENT\n2345-7,LL360-9,COMPONENT,Primary,COMPONENT\n2345-7,LP14635-4,COMPONENT,Primary\n2345-7,LP14635-4,COMPONENT,Primary,COMPONENT\n"
    );
    let results: Vec<Result<PartLink, TableError>> =
        PartLinkReader::new(text.as_bytes()).unwrap().collect();
    assert!(matches!(
        &results[0],
        Err(TableError::Field {
            line: 2,
            column: "LoincNumber",
            error: FieldError::Code(CodeError::CheckDigitMismatch {
                expected: 6,
                found: 5
            }),
        })
    ));
    assert!(matches!(
        &results[1],
        Err(TableError::Field {
            line: 3,
            column: "PartNumber",
            error: FieldError::WrongPrefix {
                found: CodePrefix::AnswerList,
                ..
            },
        })
    ));
    assert!(matches!(
        &results[2],
        Err(TableError::FieldCount {
            line: 4,
            expected: 5,
            found: 4
        })
    ));
    assert!(results[3].is_ok());
}

#[test]
fn missing_link_column_is_an_error() {
    let header = "LoincNumber,PartNumber,PartTypeName,LinkTypeName\n";
    match PartLinkReader::new(header.as_bytes()) {
        Err(TableError::MissingColumn { name: "Property" }) => {}
        other => panic!("expected a missing Property column, got {other:?}"),
    }
    assert!(matches!(
        PartLinkReader::new("".as_bytes()),
        Err(TableError::MissingHeader)
    ));
}

#[test]
fn accessory_files_follow_the_table_rules_for_bad_input() {
    // spec/07 rule 1: spec/05 rules 4, 8, and 9 hold here too.
    let repeated = "PartNumber,PartTypeName,PartName,Status,PartName\n";
    assert!(matches!(
        PartReader::new(repeated.as_bytes()),
        Err(TableError::DuplicateColumn { name: "PartName" })
    ));
    let mut text = b"PartNumber,PartTypeName,PartName,Status\nLP14635-4,a\"b,\"x\n\
        LP14635-4,COMPONENT,Fake,ACTIVE\n\",z\n"
        .to_vec();
    text.extend_from_slice(b"LP14635-4,COMPONENT,\xe9,ACTIVE\n");
    text.extend_from_slice(b"LP14635-4,COMPONENT,Glucose,ACTIVE\n");
    let mut reader = PartReader::new(text.as_slice()).unwrap();
    let mut seen = Vec::new();
    while let Some(row) = reader.next() {
        let row = row.map_or_else(|e| e.to_string(), |p| p.name);
        seen.push((row, reader.line(), reader.last_line()));
    }
    assert_eq!(
        seen,
        [
            ("line 2: '\"' inside an unquoted field".to_owned(), 2, 4),
            ("line 5: not valid UTF-8".to_owned(), 5, 5),
            ("Glucose".to_owned(), 6, 6),
        ]
    );
    let links = "LoincNumber,PartNumber,PartTypeName,LinkTypeName,Property\n\
                 8480-6,LP14635-4,COMPONENT,Primary,\"two\nlines\"\n";
    let mut reader = PartLinkReader::new(links.as_bytes()).unwrap();
    assert!(reader.next().unwrap().is_ok());
    assert_eq!((reader.line(), reader.last_line()), (2, 3));
}

#[test]
fn trailing_blanks_do_not_extend_the_last_record() {
    // spec/05 rule 9 and spec/07 rule 1.
    for row in ["LP14635-4,COMPONENT,Glucose,ACTIVE", "bad\"quote"] {
        let csv = format!("PartNumber,PartTypeName,PartName,Status\n{row}\n\n\r\n");
        let mut reader = PartReader::new(csv.as_bytes()).unwrap();
        assert!(reader.next().is_some());
        assert_eq!((reader.line(), reader.last_line()), (2, 2));
        assert!(reader.next().is_none());
        assert_eq!((reader.line(), reader.last_line()), (2, 2));
    }
}
