//! A search index returns exactly what plain search returns (spec/06 rule 6).
//!
//! The rows below are a few well-known terms, abridged and hand-typed for
//! testing. This material contains content from LOINC (https://loinc.org).
//! LOINC is copyright © Regenstrief Institute, Inc. and the Logical
//! Observation Identifiers Names and Codes (LOINC) Committee and is available
//! at no cost under the license at https://loinc.org/license. LOINC® is a
//! registered United States trademark of Regenstrief Institute, Inc.

#![expect(
    clippy::unwrap_used,
    reason = "test helpers outside #[test] functions may panic on a broken fixture"
)]

use loinc_core::prelude::*;

const TABLE: &str = "LOINC_NUM,COMPONENT,PROPERTY,TIME_ASPCT,SYSTEM,SCALE_TYP,METHOD_TYP,CLASS,CLASSTYPE,STATUS,LONG_COMMON_NAME,SHORTNAME,RELATEDNAMES2
8480-6,Intravascular systolic,Pres,Pt,Arterial system,Qn,,BP.ATOM,2,ACTIVE,Systolic blood pressure,BP sys,Blood pressure; Pressure; Systolic; SBP
8462-4,Intravascular diastolic,Pres,Pt,Arterial system,Qn,,BP.ATOM,2,ACTIVE,Diastolic blood pressure,BP dias,Blood pressure; Pressure; Diastolic; DBP
2345-7,Glucose,MCnc,Pt,Ser/Plas,Qn,,CHEM,1,ACTIVE,Glucose [Mass/volume] in Serum or Plasma,Glucose SerPl-mCnc,Gluc; Glu; Serum; plasma
718-7,Hemoglobin,MCnc,Pt,Bld,Qn,,HEM/BC,1,ACTIVE,Hemoglobin [Mass/volume] in Blood,Hgb Bld-mCnc,Haemoglobin; HGB; Hämoglobin
5792-7,Glucose,MCnc,Pt,Urine,Qn,Test strip,UA,1,DISCOURAGED,Glucose [Mass/volume] in Urine by Test strip,Glucose Ur Strip-mCnc,
11491-6,Placeholder,Prid,Pt,XXX,Nom,,CHEM,1,ACTIVE,Placeholder term 11491-6,,
";

fn store() -> LoincStore {
    LoincStore::from_reader(TABLE.as_bytes()).unwrap()
}

fn codes(terms: &[&LoincTerm]) -> Vec<String> {
    terms.iter().map(|t| t.code.to_string()).collect()
}

/// The index and the scan agree on `query`; returns the codes found.
fn same(store: &LoincStore, query: &str) -> Vec<String> {
    let index = store.search_index();
    let scanned = codes(&store.search(query));
    assert_eq!(codes(&index.search(query)), scanned, "query {query:?}");
    scanned
}

#[test]
fn agrees_on_the_plan_cases() {
    let store = store();
    // Whole word, in code order.
    assert_eq!(same(&store, "glucose"), ["2345-7", "5792-7"]);
    // Mid-word fragments.
    assert_eq!(same(&store, "ucos rum"), ["2345-7"]);
    // Mixed case.
    assert_eq!(same(&store, "GlUcOsE uRiNe"), ["5792-7"]);
    // A synonym.
    assert_eq!(same(&store, "haemoglobin"), ["718-7"]);
    // Multiword across names and synonyms.
    assert_eq!(same(&store, "blood pressure sbp"), ["8480-6"]);
    // Empty and whitespace-only queries match nothing.
    assert!(same(&store, "").is_empty());
    assert!(same(&store, "   ").is_empty());
    // Words shorter than three bytes fall back to a scan.
    assert_eq!(same(&store, "bp"), ["8462-4", "8480-6"]);
    // A code, including a published invalid-check-digit code.
    assert_eq!(same(&store, "8480-6"), ["8480-6"]);
    assert_eq!(same(&store, "11491-6"), ["11491-6"]);
    // Non-ASCII text.
    assert_eq!(same(&store, "HÄMO"), ["718-7"]);
    // No match, including a window no term holds.
    assert!(same(&store, "zzzz").is_empty());
    assert!(same(&store, "glucose zzzz").is_empty());
}

#[test]
fn agrees_on_every_fragment_of_every_name() {
    // Every 1- to 6-character slice of each term's name, and pairs of them.
    let store = store();
    let index = store.search_index();
    let mut checked = 0_u32;
    for term in store.iter() {
        let chars: Vec<char> = term.long_common_name.chars().collect();
        for len in 1..=6 {
            for window in chars.windows(len) {
                let fragment: String = window.iter().collect();
                let pair = format!("{fragment} {}", term.code);
                for query in [fragment.as_str(), pair.as_str()] {
                    assert_eq!(
                        codes(&index.search(query)),
                        codes(&store.search(query)),
                        "query {query:?}"
                    );
                    checked = checked.checked_add(1).unwrap();
                }
            }
        }
    }
    assert!(checked > 1000);
}

#[test]
fn an_index_built_after_a_replacement_sees_it() {
    // spec/06 rule 6: the index borrows the store, so a replacement made with
    // insert is seen by any index built afterwards.
    let mut store = store();
    let mut term = store.get_str("2345-7").unwrap().clone();
    term.long_common_name = "Fasting glucose in serum".to_owned();
    assert!(store.insert(term).is_some());
    assert_eq!(same(&store, "fasting"), ["2345-7"]);
    assert!(same(&store, "plasma mass").is_empty());
}

#[test]
fn a_final_sigma_matches_any_sigma() {
    // spec/06 rule 3. Greek writes a sigma at the end of a word as `ς`.
    let table = format!(
        "{TABLE}8867-4,Placeholder,Prid,Pt,XXX,Nom,,CHEM,1,ACTIVE,\u{39f}\u{3a1}\u{39f}\u{3a3} Placeholder,,\n"
    );
    let store = LoincStore::from_reader(table.as_bytes()).unwrap();
    for query in ["\u{3a3}", "\u{3c3}", "\u{3c2}", "ορος", "ΟΡΟΣ", "οροσ"] {
        assert_eq!(same(&store, query), ["8867-4"], "{query}");
    }
}
