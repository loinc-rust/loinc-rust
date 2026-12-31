//! Integration tests: answer lists and their term bindings
//! (spec/09-answer-file.md).
//!
//! The rows below are hand-typed for testing, in the shape of the LOINC
//! answer files; codes, names, and contexts are illustrative and not checked
//! against a release. This material contains content from LOINC
//! (https://loinc.org). LOINC is copyright © Regenstrief Institute, Inc. and
//! the Logical Observation Identifiers Names and Codes (LOINC) Committee and
//! is available at no cost under the license at https://loinc.org/license.
//! LOINC® is a registered United States trademark of Regenstrief Institute,
//! Inc.

#![expect(
    clippy::unwrap_used,
    reason = "test helpers outside #[test] functions may panic on a broken fixture"
)]

use loinc_core::prelude::*;
use loinc_core::{
    AnswerIndex, AnswerIndexError, AnswerListKind, AnswerListLinkReader, AnswerListReader,
    FieldError, UnknownValue,
};

/// Columns out of release order, with an extra column. LL360-9 is enumerated
/// with sequence numbers out of file order and one unnumbered answer;
/// LL1000-0 is externally defined; LL2000-8 is a second enumerated list.
const LISTS: &str = "\"DisplayText\",\"AnswerListId\",\"AnswerListName\",\"Extra\",\"ExtDefinedYN\",\"AnswerStringId\",\"SequenceNumber\",\"ExtDefinedAnswerListCodeSystem\",\"ExtDefinedAnswerListLink\",\"AnswerListOID\",\"LocalAnswerCode\",\"Score\"
\"Negative\",\"LL360-9\",\"Pos|Neg\",\"x\",\"N\",\"LA6577-6\",\"2\",\"\",\"\",\"1.3.6.1.4.1.12009.10.1.165\",\"NEG\",\"0\"
\"Unknown\",\"LL360-9\",\"Pos|Neg\",\"x\",\"N\",\"LA4489-6\",\"\",\"\",\"\",\"1.3.6.1.4.1.12009.10.1.165\",\"\",\"\"
\"Positive\",\"LL360-9\",\"Pos|Neg\",\"x\",\"N\",\"LA6576-8\",\"1\",\"\",\"\",\"1.3.6.1.4.1.12009.10.1.165\",\"POS\",\"1\"
\"\",\"LL1000-0\",\"Organism, external\",\"x\",\"Y\",\"\",\"\",\"SNOMED CT\",\"https://example.org/organisms\",\"\",\"\",\"\"
\"Yes\",\"LL2000-8\",\"Yes|No\",\"x\",\"N\",\"LA33-6\",\"1\",\"\",\"\",\"\",\"\",\"\"
\"No\",\"LL2000-8\",\"Yes|No\",\"x\",\"N\",\"LA32-8\",\"2\",\"\",\"\",\"\",\"\",\"\"
";

/// 1-8 is bound to LL360-9 everywhere and to LL2000-8 inside one panel;
/// 2-6 is bound to the external list; one binding is repeated.
const LINKS: &str =
    "LoincNumber,AnswerListId,AnswerListLinkType,ApplicableContext,LongCommonName,AnswerListName
1-8,LL360-9,NORMATIVE,,Test one,Pos|Neg
1-8,LL2000-8,NORMATIVE,Panel 3-4,Test one,Yes|No
1-8,LL360-9,NORMATIVE,,Test one,Pos|Neg
2-6,LL1000-0,EXAMPLE,,Test two,\"Organism, external\"
11491-6,LL2000-8,PREFERRED,,Placeholder,Yes|No
";

fn index() -> AnswerIndex {
    AnswerIndex::from_readers(LISTS.as_bytes(), LINKS.as_bytes()).unwrap()
}

fn code(s: &str) -> LoincCode {
    s.parse().unwrap()
}

fn list_code(s: &str) -> PrefixedCode {
    s.parse().unwrap()
}

#[test]
fn enumerated_answers_are_in_sequence_order() {
    // spec/09 rule 6: numbered answers by number, then unnumbered ones.
    let index = index();
    let list = index.list(list_code("LL360-9")).unwrap();
    assert_eq!(list.name, "Pos|Neg");
    assert_eq!(list.oid.as_deref(), Some("1.3.6.1.4.1.12009.10.1.165"));
    assert!(!list.is_external());
    let answers: Vec<String> = list.answers().iter().map(|a| a.code.to_string()).collect();
    assert_eq!(answers, ["LA6576-8", "LA6577-6", "LA4489-6"]);
    let first = &list.answers()[0];
    assert_eq!(first.display_text.as_deref(), Some("Positive"));
    assert_eq!(first.sequence, Some(1));
    assert_eq!(first.local_code.as_deref(), Some("POS"));
    assert_eq!(first.score.as_deref(), Some("1"));
    assert_eq!(list.answers()[2].sequence, None);

    // An OID supplied only on a later row of the list is still preserved.
    let later_oid_lists =
        "AnswerListId,AnswerListName,AnswerListOID,ExtDefinedYN,AnswerStringId,SequenceNumber
LL360-9,Pos|Neg,,N,LA6576-8,1
LL360-9,Pos|Neg,1.2.3,N,LA6577-6,2
";
    let later_oid_index = AnswerIndex::from_readers(
        later_oid_lists.as_bytes(),
        "LoincNumber,AnswerListId,AnswerListLinkType\n".as_bytes(),
    )
    .unwrap();
    assert_eq!(
        later_oid_index
            .list(list_code("LL360-9"))
            .unwrap()
            .oid
            .as_deref(),
        Some("1.2.3")
    );
}

#[test]
fn an_external_list_has_no_answers() {
    // spec/09 rule 6.
    let empty = AnswerIndex::default();
    assert!(empty.is_empty());
    assert_eq!(empty.len(), 0);

    let index = index();
    let list = index.list(list_code("LL1000-0")).unwrap();
    assert!(list.is_external());
    assert!(list.answers().is_empty());
    assert_eq!(
        list.kind,
        AnswerListKind::External {
            code_system: Some("SNOMED CT".to_owned()),
            link: Some("https://example.org/organisms".to_owned()),
        }
    );
    // The external list is a valid answer list for its term.
    let bound = index.answer_list(code("2-6"), None).unwrap();
    assert!(bound.is_external());
    assert_eq!(index.len(), 3);
    assert!(!index.is_empty());

    // spec/09 rule 6: an externally defined list carrying an illustrative LA
    // placeholder row keeps its raw AnswerListRow answer, while AnswerIndex
    // keeps it external with no enumerated answers.
    let placeholder_lists =
        "AnswerListId,AnswerListName,ExtDefinedYN,AnswerStringId,SequenceNumber,DisplayText
LL1000-0,Placeholder external,Y,LA6576-8,1,Illustrative example
";
    let raw_rows: Vec<_> = AnswerListReader::new(placeholder_lists.as_bytes())
        .unwrap()
        .map(Result::unwrap)
        .collect();
    assert_eq!(raw_rows[0].answer, Some(list_code("LA6576-8")));
    let placeholder_index = AnswerIndex::from_readers(
        placeholder_lists.as_bytes(),
        "LoincNumber,AnswerListId,AnswerListLinkType\n".as_bytes(),
    )
    .unwrap();
    let placeholder = placeholder_index.list(list_code("LL1000-0")).unwrap();
    assert!(placeholder.is_external());
    assert!(placeholder.answers().is_empty());

    // Code system and link supplied on a later row of a multi-row external list
    // are also preserved.
    let multi_row_ext = "AnswerListId,AnswerListName,ExtDefinedYN,ExtDefinedAnswerListCodeSystem,ExtDefinedAnswerListLink
LL1000-0,Placeholder external,Y,,
LL1000-0,Placeholder external,Y,SNOMED CT,https://example.org/organisms
";
    let multi_ext_index = AnswerIndex::from_readers(
        multi_row_ext.as_bytes(),
        "LoincNumber,AnswerListId,AnswerListLinkType\n".as_bytes(),
    )
    .unwrap();
    assert_eq!(
        multi_ext_index.list(list_code("LL1000-0")).unwrap().kind,
        AnswerListKind::External {
            code_system: Some("SNOMED CT".to_owned()),
            link: Some("https://example.org/organisms".to_owned()),
        }
    );
}

#[test]
fn a_panel_specific_binding_wins_in_its_panel() {
    // spec/09 rules 8 and 9.
    let index = index();
    let term = code("1-8");
    let bindings = index.bindings(term);
    // File order; the repeated binding counts once.
    assert_eq!(bindings.len(), 2);
    assert_eq!(bindings[0].list, list_code("LL360-9"));
    assert_eq!(bindings[0].link_type, "NORMATIVE");
    assert_eq!(bindings[0].context, None);
    assert_eq!(bindings[1].context.as_deref(), Some("Panel 3-4"));
    let in_panel = index.answer_list(term, Some("Panel 3-4")).unwrap();
    assert_eq!(in_panel.code, list_code("LL2000-8"));
    let elsewhere = index.answer_list(term, Some("Panel 9-9")).unwrap();
    assert_eq!(elsewhere.code, list_code("LL360-9"));
    assert_eq!(
        index.answer_list(term, None).unwrap().code,
        list_code("LL360-9")
    );
}

#[test]
fn a_term_with_no_binding_is_not_an_error() {
    // spec/09 rule 9: missing input is distinct from an external list
    // (above) and from a dangling link (below).
    let index = index();
    assert!(index.bindings(code("8480-6")).is_empty());
    assert!(index.answer_list(code("8480-6"), None).is_none());
    // spec/09 rule 5: a published invalid-check-digit term code binds.
    assert_eq!(
        index
            .answer_list(code_published("11491-6"), None)
            .unwrap()
            .code,
        list_code("LL2000-8")
    );
}

fn code_published(s: &str) -> LoincCode {
    LoincCode::parse_published(s).unwrap()
}

#[test]
fn a_link_to_a_missing_list_is_an_error() {
    // spec/09 rule 7.
    let links = format!("{LINKS}1-8,LL9999-9,NORMATIVE,,Test one,Missing\n");
    let err = AnswerIndex::from_readers(LISTS.as_bytes(), links.as_bytes()).unwrap_err();
    assert!(
        matches!(err, AnswerIndexError::UnknownList { line: 7, code } if code == list_code("LL9999-9"))
    );
    assert_eq!(
        err.to_string(),
        "answer list link file: line 7: list LL9999-9 is not in the answer list file"
    );
}

#[test]
fn list_consistency_errors() {
    // spec/09 rule 7.
    let header = "AnswerListId,AnswerListName,ExtDefinedYN,AnswerStringId,SequenceNumber\n";
    let links = "LoincNumber,AnswerListId,AnswerListLinkType\n";
    let build = |rows: &str| {
        AnswerIndex::from_readers(format!("{header}{rows}").as_bytes(), links.as_bytes())
            .unwrap_err()
    };
    let renamed = build("LL360-9,Pos|Neg,N,LA6576-8,1\nLL360-9,Other,N,LA6577-6,2\n");
    assert!(matches!(
        renamed,
        AnswerIndexError::InconsistentList { line: 3, .. }
    ));
    assert!(!renamed.to_string().is_empty());
    assert!(std::error::Error::source(&renamed).is_none());
    let flipped = build("LL360-9,Pos|Neg,N,LA6576-8,1\nLL360-9,Pos|Neg,Y,,\n");
    assert!(matches!(
        flipped,
        AnswerIndexError::InconsistentList { line: 3, .. }
    ));
    // spec/09 rule 7. An OID, code system or link may not change either.
    let header = "AnswerListId,AnswerListName,ExtDefinedYN,AnswerStringId,AnswerListOID,ExtDefinedAnswerListCodeSystem,ExtDefinedAnswerListLink\n";
    let build_rows = |rows: &str| {
        AnswerIndex::from_readers(format!("{header}{rows}").as_bytes(), links.as_bytes())
    };
    for rows in [
        "LL360-9,A,N,LA6576-8,1.2,,\nLL360-9,A,N,LA6577-6,9.9,,\n",
        "LL360-9,A,Y,,,x,\nLL360-9,A,Y,,,y,\n",
        "LL360-9,A,Y,,,,http://a\nLL360-9,A,Y,,,,http://b\n",
    ] {
        assert!(
            matches!(
                build_rows(rows),
                Err(AnswerIndexError::InconsistentList { line: 3, .. })
            ),
            "{rows}"
        );
    }
    let filled = build_rows(
        "LL360-9,A,N,LA6576-8,,,\nLL360-9,A,N,LA6577-6,1.2,,\nLL360-9,A,N,LA6578-4,,,\n",
    )
    .expect("an empty value disagrees with nothing");
    assert_eq!(
        filled
            .list_str("LL360-9")
            .and_then(|list| list.oid.as_deref()),
        Some("1.2")
    );

    let unanswered = build("LL360-9,Pos|Neg,N,,1\n");
    assert!(matches!(
        unanswered,
        AnswerIndexError::MissingAnswer { line: 2, .. }
    ));
    assert!(!unanswered.to_string().is_empty());
    assert!(std::error::Error::source(&unanswered).is_none());
}

#[test]
fn row_errors_name_line_column_and_file() {
    // spec/09 rules 1, 3, and 4: each bad row is its own error, and reading continues.
    let text = "AnswerListId,AnswerListName,ExtDefinedYN,AnswerStringId,SequenceNumber
LA6576-8,Pos|Neg,N,LA6576-8,1
LL360-9,Pos|Neg,Yes,LA6576-8,1
LL360-9,Pos|Neg,N,LP14635-4,1
LL360-9,Pos|Neg,N,LA6576-8,1.5
LL360-9,Pos|Neg,N,LA6576-8,1
";
    let results: Vec<_> = AnswerListReader::new(text.as_bytes()).unwrap().collect();
    assert_eq!(results.len(), 5);
    assert!(matches!(
        &results[0],
        Err(TableError::Field {
            line: 2,
            column: "AnswerListId",
            error: FieldError::WrongPrefix {
                expected: CodePrefix::AnswerList,
                found: CodePrefix::Answer
            },
        })
    ));
    assert!(matches!(
        &results[1],
        Err(TableError::Field { line: 3, column: "ExtDefinedYN", error: FieldError::Value(UnknownValue { found, .. }) }) if found == "Yes"
    ));
    assert!(matches!(
        &results[2],
        Err(TableError::Field {
            line: 4,
            column: "AnswerStringId",
            error: FieldError::WrongPrefix {
                expected: CodePrefix::Answer,
                found: CodePrefix::Part
            },
        })
    ));
    assert!(matches!(
        &results[3],
        Err(TableError::Field {
            line: 5,
            column: "SequenceNumber",
            ..
        })
    ));
    assert!(results[4].is_ok());

    let err = AnswerIndex::from_readers(
        text.as_bytes(),
        "LoincNumber,AnswerListId,AnswerListLinkType\n".as_bytes(),
    )
    .unwrap_err();
    assert!(
        err.to_string()
            .starts_with("answer list file: line 2: AnswerListId:")
    );
    assert!(std::error::Error::source(&err).is_some());

    // A CSV syntax error in AnswerList.csv yields an error at the row's line and continues.
    let csv_err_text = "AnswerListId,AnswerListName,ExtDefinedYN,AnswerStringId\n\
                        a\"b\n\
                        LL360-9,Pos|Neg,N,LA6576-8\n";
    let mut reader = AnswerListReader::new(csv_err_text.as_bytes()).unwrap();
    assert!(matches!(
        reader.next(),
        Some(Err(TableError::Csv(
            loinc_core::csv::CsvError::StrayQuote { line: 2 }
        )))
    ));
    assert_eq!(reader.line(), 2);
    assert_eq!(
        reader.next().unwrap().unwrap().answer,
        Some(list_code("LA6576-8"))
    );
    assert!(reader.next().is_none());
}

#[test]
fn missing_columns_are_errors() {
    // spec/09 rules 2 and 5.
    assert!(matches!(
        AnswerListReader::new("AnswerListId,AnswerListName\n".as_bytes()),
        Err(TableError::MissingColumn {
            name: "ExtDefinedYN"
        })
    ));
    assert!(matches!(
        AnswerListLinkReader::new("LoincNumber,AnswerListId\n".as_bytes()),
        Err(TableError::MissingColumn {
            name: "AnswerListLinkType"
        })
    ));
    let err = AnswerIndex::from_readers(LISTS.as_bytes(), "LoincNumber\n".as_bytes()).unwrap_err();
    assert!(matches!(
        err,
        AnswerIndexError::Links(TableError::MissingColumn { .. })
    ));
    assert!(err.to_string().starts_with("answer list link file:"));
}

#[test]
fn links_read_in_file_order() {
    // spec/09 rule 5.
    let links: Vec<_> = AnswerListLinkReader::new(LINKS.as_bytes())
        .unwrap()
        .map(Result::unwrap)
        .collect();
    assert_eq!(links.len(), 5);
    assert_eq!(links[1].context.as_deref(), Some("Panel 3-4"));
    assert_eq!(links[3].list_name.as_deref(), Some("Organism, external"));
    assert_eq!(links[0].term_name.as_deref(), Some("Test one"));
}

#[test]
fn link_reader_errors_and_continues() {
    // spec/09 rules 1 and 5.
    let text = "LoincNumber,AnswerListId,AnswerListLinkType\n8480-5,LL360-9,NORMATIVE\na\"b\n8480-6,LL360-9,NORMATIVE\n";
    let mut reader = AnswerListLinkReader::new(text.as_bytes()).unwrap();
    assert!(matches!(
        reader.next(),
        Some(Err(loinc_core::TableError::Field {
            line: 2,
            column: "LoincNumber",
            error: FieldError::Code(CodeError::CheckDigitMismatch {
                expected: 6,
                found: 5
            }),
        }))
    ));
    assert_eq!(reader.line(), 2);
    assert!(matches!(
        reader.next(),
        Some(Err(loinc_core::TableError::Csv(
            loinc_core::csv::CsvError::StrayQuote { line: 3 }
        )))
    ));
    assert_eq!(reader.line(), 3);
    assert_eq!(reader.next().unwrap().unwrap().term, code("8480-6"));
    assert_eq!(reader.line(), 4);
    assert!(reader.next().is_none());
}

#[test]
fn lists_lookup_by_str_and_numeric_order() {
    // spec/02 rule 5, spec/09 rule 6.
    let index = index();
    assert_eq!(index.list_str("LL360-9").unwrap().name, "Pos|Neg");
    assert!(index.list_str("LL9999-9").is_none());
    assert!(index.list_str("LP14635-4").is_none());
    assert!(index.list_str("not a code").is_none());

    let codes: Vec<String> = index.lists().map(|l| l.code.to_string()).collect();
    assert_eq!(codes, ["LL360-9", "LL1000-0", "LL2000-8"]);
}

#[test]
fn last_line_is_the_end_of_a_row() {
    // spec/05 rule 9, through spec/09 rule 1.
    let lists = "AnswerListId,AnswerListName,ExtDefinedYN\nLL360-9,\"two\nlines\",N\n";
    let mut reader = AnswerListReader::new(lists.as_bytes()).unwrap();
    assert_eq!(reader.next().unwrap().unwrap().list_name, "two\nlines");
    assert_eq!((reader.line(), reader.last_line()), (2, 3));
    let links = "LoincNumber,AnswerListId,AnswerListLinkType\n8480-6,LL360-9,\"two\nlines\"\n";
    let mut reader = AnswerListLinkReader::new(links.as_bytes()).unwrap();
    assert!(reader.next().unwrap().is_ok());
    assert_eq!((reader.line(), reader.last_line()), (2, 3));
}
