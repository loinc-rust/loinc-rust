//! Fictional terms through the wrapper's `fake` feature (spec/12 rule 3).
//!
//! ```sh
//! cargo run -p loinc-rust --features fake --example fake_store
//! ```

use loinc_rust::fake::{FakeError, FakeOptions, generate};

fn main() -> Result<(), FakeError> {
    let store = generate(&FakeOptions::new().with_terms(200))?.store();
    for term in store.search("glucose").into_iter().take(3) {
        println!("{}  {}", term.code, term.long_common_name);
    }
    Ok(())
}
