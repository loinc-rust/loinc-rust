//! Print fictional LOINC codes: term codes, then a few of each prefix.
//!
//! ```sh
//! cargo run -p loinc-random --example random_codes            # seed 1
//! cargo run -p loinc-random --example random_codes -- 42      # another seed
//! ```

#![forbid(unsafe_code)]

use loinc_random::{is_fictional, loinc_codes, prefixed_codes};
use loinc_rust::CodePrefix;
use std::error::Error;

fn main() -> Result<(), Box<dyn Error>> {
    let seed: u64 = match std::env::args().nth(1) {
        Some(text) => text.parse()?,
        None => 1,
    };

    println!("term codes (seed {seed}):");
    for code in loinc_codes(seed, 5)? {
        // Every generated code is valid, and recognisably fictional.
        assert!(code.has_valid_check_digit() && is_fictional(code.item()));
        println!("  {code}");
    }

    for prefix in CodePrefix::ALL {
        let codes: Vec<String> = prefixed_codes(seed, prefix, 3)?
            .iter()
            .map(ToString::to_string)
            .collect();
        println!("{prefix} codes: {}", codes.join(" "));
    }
    Ok(())
}
