//! Integration tests: a generated release written to disk reads back
//! through every loinc-rust reader (spec/10 rule 9), and the crate keeps
//! the zero-dependency rule (CLAUDE.md rule 2).

#![forbid(unsafe_code)]
#![expect(
    clippy::expect_used,
    reason = "test helpers may panic on a broken fixture"
)]

use loinc_random::{
    ANSWER_LINK_PATH, ANSWER_LIST_PATH, LOINC_TABLE_PATH, PART_LINK_PATH, PART_PATH, RandomOptions,
    generate, is_fictional,
};
use loinc_rust::prelude::*;
use std::fs::File;
use std::io::BufReader;

fn open(path: std::path::PathBuf) -> BufReader<File> {
    BufReader::new(File::open(path).expect("written file"))
}

#[test]
fn a_written_release_loads_like_a_real_one() {
    let dir = std::env::temp_dir().join(format!("loinc-random-it-{}", std::process::id()));
    let options = RandomOptions::new()
        .with_terms(1_000)
        .with_seed(2026)
        .with_answer_lists(10);
    let release = generate(&options).unwrap();
    release.write_release(&dir).unwrap();

    // The table streams without a single row error (spec/05 rule 8).
    let mut rows = 0;
    for row in LoincTableReader::new(open(dir.join(LOINC_TABLE_PATH))).unwrap() {
        let term = row.unwrap();
        assert!(is_fictional(term.code.item()));
        rows += 1;
    }
    assert_eq!(rows, 1_000);

    let store = LoincStore::from_reader(open(dir.join(LOINC_TABLE_PATH))).unwrap();
    assert_eq!(store, release.store());

    let parts =
        PartIndex::from_readers(open(dir.join(PART_PATH)), open(dir.join(PART_LINK_PATH))).unwrap();
    let part = release
        .parts
        .iter()
        .find(|p| p.name == "Glucose")
        .expect("a Glucose part");
    let by_code = parts.terms(&store, part.code);
    let by_text = store.with_part(Axis::Component, "Glucose");
    assert_eq!(
        by_code, by_text,
        "the Part index agrees with the axis filter"
    );

    let answers = AnswerIndex::from_readers(
        open(dir.join(ANSWER_LIST_PATH)),
        open(dir.join(ANSWER_LINK_PATH)),
    )
    .unwrap();
    assert_eq!(answers.len(), 10);
    for link in &release.answer_links {
        let list = answers.answer_list(link.term, None).expect("bound list");
        assert!(list.answers().len() >= 2);
        let term = store.get(link.term).expect("bound term is in the store");
        assert_eq!(term.parts.scale, Scale::Ordinal);
    }
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn dependencies_are_workspace_crates_only() {
    // CLAUDE.md rule 2: no external dependencies, dev-dependencies included.
    let manifest = include_str!("../Cargo.toml");
    let dependencies: Vec<&str> = manifest
        .split("[dependencies]")
        .nth(1)
        .expect("a [dependencies] table")
        .lines()
        .map(str::trim)
        .take_while(|l| !l.starts_with('['))
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .collect();
    assert_eq!(dependencies, ["loinc-rust.workspace = true"]);
    assert!(!manifest.contains("[dev-dependencies]"));
}
