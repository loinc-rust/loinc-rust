//! Generate a fictional release in memory and query it with the
//! `loinc-rust` types: the store, the Part index, and the answer index.
//! No files, no LOINC download.
//!
//! ```sh
//! cargo run -p loinc-random --example synthetic_store
//! ```

#![forbid(unsafe_code)]

use loinc_random::{RandomOptions, generate};
use loinc_rust::prelude::*;
use std::error::Error;

fn main() -> Result<(), Box<dyn Error>> {
    let options = RandomOptions::new()
        .with_terms(2_000)
        .with_seed(7)
        .with_answer_lists(12);
    let release = generate(&options)?;
    let store = release.store();
    println!(
        "{} terms, {} Parts, {} answer lists",
        store.len(),
        release.parts.len(),
        release.answer_lists.len()
    );

    // Text search, exactly as on a real table (spec/06 rule 3).
    println!("\nsearch \"glucose serum\":");
    for term in store.search("glucose serum").into_iter().take(5) {
        println!("  {}  {}", term.code, term.long_common_name);
    }

    // Axis filters (spec/06 rule 5).
    let urine = store.with_part(Axis::System, "Urine");
    println!("\n{} terms on urine", urine.len());

    // Parts by code (spec/08): which terms use the Part for "Hemoglobin"?
    let parts = release.part_index()?;
    if let Some(part) = release.parts.iter().find(|p| p.name == "Hemoglobin") {
        let terms = parts.terms(&store, part.code);
        println!(
            "{} ({}) is used by {} terms",
            part.code,
            part.name,
            terms.len()
        );
    }

    // Answer lists (spec/09): the list bound to the first ordinal term.
    let answers = release.answer_index()?;
    if let Some(link) = release.answer_links.first() {
        let term = store.get(link.term).ok_or("bound term")?;
        let list = answers.answer_list(link.term, None).ok_or("bound list")?;
        println!("\n{}  {}", term.code, term.long_common_name);
        println!("  answer list {} ({}):", list.code, list.name);
        for answer in list.answers() {
            println!(
                "    {}  {}",
                answer.code,
                answer.display_text.as_deref().unwrap_or("")
            );
        }
    }
    Ok(())
}
