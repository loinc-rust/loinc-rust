//! One dependency, the core types (spec/12 rule 2).
//!
//! ```sh
//! cargo run -p loinc-rust --example quick_start
//! ```

use loinc_rust::prelude::*;

fn main() -> Result<(), loinc_rust::CodeError> {
    let code: LoincCode = "8480-6".parse()?; // Systolic blood pressure
    println!(
        "{code}: item {}, check digit {}",
        code.item(),
        code.check_digit()
    );
    println!("{}", LoincCode::from_item(2345)?);
    Ok(())
}
