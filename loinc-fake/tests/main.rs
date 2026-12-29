//! Integration tests: a generated release written to disk reads back
//! through every loinc-core reader (spec/10 rule 9), and the crate keeps
//! the zero-dependency rule (CLAUDE.md rule 2).

#![forbid(unsafe_code)]
#![expect(
    clippy::expect_used,
    reason = "test helpers may panic on a broken fixture"
)]

use loinc_core::prelude::*;
use loinc_fake::{
    ANSWER_LINK_PATH, ANSWER_LIST_PATH, FakeOptions, LOINC_TABLE_PATH, PART_LINK_PATH, PART_PATH,
    generate, is_fictional,
};
use std::fs::File;
use std::io::BufReader;

fn open(path: std::path::PathBuf) -> BufReader<File> {
    BufReader::new(File::open(path).expect("written file"))
}

#[test]
fn a_written_release_loads_like_a_real_one() {
    let dir = std::env::temp_dir().join(format!("loinc-fake-it-{}", std::process::id()));
    let options = FakeOptions::new()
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
    // Cargo expands workspace dependencies into separate tables when packaging.
    // Check the same source declarations in a checkout and an unpacked crate.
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
    assert_eq!(dependencies, ["loinc-core.workspace = true"]);
    assert!(!manifest.contains("dev-dependencies]"));
    assert!(!manifest.contains("build-dependencies]"));
}

#[test]
fn the_license_texts_are_in_the_crate() {
    // spec/12 rule 5.
    for file in ["LICENSE-MIT", "LICENSE-APACHE"] {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(file);
        assert!(path.is_file(), "{file}");
    }
}

/// 64-bit FNV-1a: enough to notice a change, with no dependency.
fn checksum(text: &str) -> u64 {
    text.bytes().fold(0xcbf2_9ce4_8422_2325, |hash, byte| {
        (hash ^ u64::from(byte)).wrapping_mul(0x0000_0100_0000_01b3)
    })
}

#[test]
fn generated_output_never_changes() {
    // spec/10 rule 1: the same options give the same output in every
    // release. If this fails, either undo the change or make it a
    // deliberate one: record it in the release notes, then update these.
    let options = FakeOptions::new()
        .with_seed(7)
        .with_terms(500)
        .with_answer_lists(12);
    let release = generate(&options).unwrap();
    let codes: Vec<String> = loinc_fake::prefixed_codes(7, CodePrefix::Group, 100)
        .unwrap()
        .iter()
        .map(ToString::to_string)
        .collect();
    let sums = [
        ("Loinc.csv", checksum(&release.loinc_table_csv())),
        ("Part.csv", checksum(&release.part_csv())),
        (
            "LoincPartLink_Primary.csv",
            checksum(&release.part_link_csv()),
        ),
        ("AnswerList.csv", checksum(&release.answer_list_csv())),
        (
            "LoincAnswerListLink.csv",
            checksum(&release.answer_link_csv()),
        ),
        ("LG codes", checksum(&codes.join("\n"))),
    ];
    assert_eq!(
        sums,
        [
            ("Loinc.csv", 4_238_015_726_689_120_491),
            ("Part.csv", 14_561_214_247_974_511_048),
            ("LoincPartLink_Primary.csv", 2_571_669_654_961_586_152),
            ("AnswerList.csv", 2_366_244_381_298_415_399),
            ("LoincAnswerListLink.csv", 8_457_112_844_360_269_186),
            ("LG codes", 17_108_400_145_576_935_172),
        ]
    );
}
