//! Integration tests: find terms by Part code (spec/08-part-index.md).
//!
//! The rows below are hand-typed for testing, in the shape of the LOINC table
//! and Part files; Part codes and names are illustrative and not checked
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

use loinc_rust::prelude::*;
use loinc_rust::{PartIndexError, TableError};

const TERMS: &str = "LOINC_NUM,COMPONENT,PROPERTY,TIME_ASPCT,SYSTEM,SCALE_TYP,METHOD_TYP,CLASS,CLASSTYPE,STATUS,LONG_COMMON_NAME
2345-7,Glucose,MCnc,Pt,Ser/Plas,Qn,,CHEM,1,ACTIVE,Glucose [Mass/volume] in Serum or Plasma
5792-7,Glucose,MCnc,Pt,Urine,Qn,Test strip,UA,1,DISCOURAGED,Glucose [Mass/volume] in Urine by Test strip
8480-6,Intravascular systolic,Pres,Pt,Arterial system,Qn,,BP.ATOM,2,ACTIVE,Systolic blood pressure
";

/// Two Parts named "Glucose" with different codes (spec/08 rule 6).
const PARTS: &str = "PartNumber,PartTypeName,PartName,PartDisplayName,Status
LP14635-4,COMPONENT,Glucose,Glucose,ACTIVE
LP7576-4,SYSTEM,Ser/Plas,Serum or plasma,ACTIVE
LP100-1,COMPONENT,Glucose,Glucose,ACTIVE
LP200-9,CLASS,CHEM,Chemistry,ACTIVE
";

/// Two terms share LP14635-4; 2345-7 has several Parts; one link is repeated;
/// 1-8 is not in the term store.
const LINKS: &str = "LoincNumber,PartNumber,PartTypeName,LinkTypeName,Property
5792-7,LP14635-4,COMPONENT,Primary,http://loinc.org/property/COMPONENT
2345-7,LP14635-4,COMPONENT,Primary,http://loinc.org/property/COMPONENT
2345-7,LP7576-4,SYSTEM,Primary,http://loinc.org/property/SYSTEM
2345-7,LP14635-4,COMPONENT,Primary,http://loinc.org/property/COMPONENT
1-8,LP14635-4,COMPONENT,Primary,http://loinc.org/property/COMPONENT
8480-6,LP100-1,COMPONENT,Primary,http://loinc.org/property/COMPONENT
";

fn index() -> PartIndex {
    PartIndex::from_readers(PARTS.as_bytes(), LINKS.as_bytes()).unwrap()
}

fn code(s: &str) -> LoincCode {
    s.parse().unwrap()
}

fn part(s: &str) -> PrefixedCode {
    s.parse().unwrap()
}

fn strings<T: ToString>(items: impl IntoIterator<Item = T>) -> Vec<String> {
    items.into_iter().map(|item| item.to_string()).collect()
}

#[test]
fn two_terms_share_a_part_uniquely_in_code_order() {
    // spec/08 rules 3 and 5: the repeated 2345-7 link counts once, and the
    // terms come back in numeric code order, not file order.
    let index = index();
    assert_eq!(
        strings(index.term_codes(part("LP14635-4"))),
        ["1-8", "2345-7", "5792-7"]
    );
}

#[test]
fn query_against_a_store_skips_absent_terms() {
    // spec/08 rule 4: 1-8 is linked but not in the store.
    let store = LoincStore::from_reader(TERMS.as_bytes()).unwrap();
    let index = index();
    let terms = index.terms(&store, part("LP14635-4"));
    assert_eq!(strings(terms.iter().map(|t| t.code)), ["2345-7", "5792-7"]);
}

#[test]
fn parts_with_the_same_name_stay_distinct() {
    // spec/08 rule 6: both Parts are named "Glucose", but only LP100-1 links
    // to 8480-6, and a text match on the component axis cannot tell them apart.
    let store = LoincStore::from_reader(TERMS.as_bytes()).unwrap();
    let index = index();
    assert_eq!(index.part(part("LP100-1")).unwrap().name, "Glucose");
    assert_eq!(index.part(part("LP14635-4")).unwrap().name, "Glucose");
    assert_eq!(strings(index.term_codes(part("LP100-1"))), ["8480-6"]);
    assert!(
        !index
            .term_codes(part("LP14635-4"))
            .contains(&code("8480-6"))
    );
    // The axis text filter (spec/06 rule 5) still works without the index.
    assert_eq!(store.with_part(Axis::Component, "glucose").len(), 2);
}

#[test]
fn a_term_with_several_parts() {
    // spec/08 rule 5: unique, in Part code order.
    let index = index();
    let parts = index.parts_of(code("2345-7"));
    assert_eq!(
        strings(parts.iter().map(|p| p.code)),
        ["LP7576-4", "LP14635-4"]
    );
    assert!(index.parts_of(code("718-7")).is_empty());
    assert!(index.term_codes(part("LP200-9")).is_empty());
}

#[test]
fn lookup_and_listing() {
    let empty = PartIndex::default();
    assert!(empty.is_empty());
    assert_eq!(empty.len(), 0);

    let index = index();
    assert_eq!(index.len(), 4);
    assert!(!index.is_empty());
    assert_eq!(index.part_str("LP200-9").unwrap().part_type, "CLASS");
    assert!(index.part_str("LP999-9").is_none());
    assert!(index.part_str("not a code").is_none());
    assert_eq!(
        strings(index.parts().map(|p| p.code)),
        ["LP100-1", "LP200-9", "LP7576-4", "LP14635-4"]
    );
}

#[test]
fn duplicate_part_is_an_error() {
    // spec/08 rule 2.
    let parts = format!("{PARTS}LP7576-4,SYSTEM,Ser/Plas,Serum or plasma,ACTIVE\n");
    let err = PartIndex::from_readers(parts.as_bytes(), LINKS.as_bytes()).unwrap_err();
    assert!(
        matches!(err, PartIndexError::DuplicatePart { line: 6, code } if code == part("LP7576-4"))
    );
    assert_eq!(
        err.to_string(),
        "Part file: line 6: duplicate Part LP7576-4"
    );
    assert!(std::error::Error::source(&err).is_none());
}

#[test]
fn link_to_an_unknown_part_is_an_error() {
    // spec/08 rule 2.
    let links = format!("{LINKS}2345-7,LP300-7,CLASS,Primary,http://loinc.org/property/CLASS\n");
    let err = PartIndex::from_readers(PARTS.as_bytes(), links.as_bytes()).unwrap_err();
    assert!(
        matches!(err, PartIndexError::UnknownPart { line: 8, code } if code == part("LP300-7"))
    );
    assert_eq!(
        err.to_string(),
        "Part link file: line 8: Part LP300-7 is not in the Part file"
    );
    assert!(std::error::Error::source(&err).is_none());
}

#[test]
fn row_errors_say_which_file() {
    // spec/08 rule 2: the error names the file it came from.
    let bad_parts = "PartNumber,PartTypeName,PartName,Status\nLA6576-8,COMPONENT,Positive,ACTIVE\n";
    let err = PartIndex::from_readers(bad_parts.as_bytes(), LINKS.as_bytes()).unwrap_err();
    assert!(matches!(
        err,
        PartIndexError::Parts(TableError::Field { line: 2, .. })
    ));
    assert!(
        err.to_string()
            .starts_with("Part file: line 2: PartNumber:")
    );
    assert!(std::error::Error::source(&err).is_some());

    let bad_links = "LoincNumber,PartNumber\n";
    let err = PartIndex::from_readers(PARTS.as_bytes(), bad_links.as_bytes()).unwrap_err();
    assert!(matches!(
        err,
        PartIndexError::Links(TableError::MissingColumn {
            name: "PartTypeName"
        })
    ));
    assert_eq!(
        err.to_string(),
        "Part link file: the LOINC table header has no PartTypeName column"
    );
}
