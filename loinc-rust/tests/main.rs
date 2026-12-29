//! The wrapper re-exports the workspace crates by feature (spec/12) and
//! depends on nothing else (CLAUDE.md rule 2).

#![forbid(unsafe_code)]

#[test]
fn core_is_always_there() {
    // spec/12 rule 2. The types are loinc-core's own, not copies.
    let code: Option<loinc_rust::LoincCode> = loinc_core::LoincCode::from_item(8480).ok();
    assert_eq!(code.map(|c| c.to_string()), Some("8480-6".to_owned()));
    assert!("8480-5".parse::<loinc_rust::prelude::LoincCode>().is_err());
}

#[cfg(feature = "fake")]
#[test]
fn fake_is_behind_its_feature() {
    // spec/12 rule 3.
    let release = loinc_rust::fake::generate(&loinc_rust::fake::FakeOptions::new().with_terms(3))
        .expect("three terms");
    let store: loinc_rust::LoincStore = release.store();
    assert_eq!(store.len(), 3);
}

#[cfg(feature = "cli")]
#[test]
fn cli_is_behind_its_feature() {
    // spec/12 rule 3.
    let out = loinc_rust::cli::run(&["check-digit".to_owned(), "8480".to_owned()]);
    assert_eq!(out.ok().as_deref(), Some("8480-6\n"));
}

#[test]
fn features_add_workspace_crates_only() {
    // spec/12 rules 1 and 3.
    // Cargo expands workspace dependencies into separate tables when packaging.
    // Check the same source declarations in a checkout and an unpacked crate.
    let original = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("Cargo.toml.orig");
    let manifest = if original.is_file() {
        std::fs::read_to_string(original).expect("packaged source manifest")
    } else {
        include_str!("../Cargo.toml").to_owned()
    };
    let table = |name: &str| -> Vec<&str> {
        manifest
            .split(name)
            .nth(1)
            .expect("the table")
            .lines()
            .map(str::trim)
            .take_while(|l| !l.starts_with('['))
            .filter(|l| !l.is_empty() && !l.starts_with('#'))
            .collect()
    };
    let dependencies: Vec<&str> = table("\n[dependencies]\n")
        .iter()
        .filter_map(|l| l.split([' ', '=', '.']).next())
        .collect();
    assert_eq!(dependencies, ["loinc-cli", "loinc-core", "loinc-fake"]);
    assert!(!manifest.contains("dev-dependencies]"));
    assert!(!manifest.contains("build-dependencies]"));
    assert!(table("\n[features]\n").contains(&"default = []"));
}

#[test]
fn the_license_texts_are_in_the_crate() {
    // spec/12 rule 5.
    for file in ["LICENSE-MIT", "LICENSE-APACHE"] {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(file);
        assert!(path.is_file(), "{file}");
    }
}
