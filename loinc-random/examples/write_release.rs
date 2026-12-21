//! Write a fictional release directory laid out like a LOINC download.
//!
//! ```sh
//! cargo run -p loinc-random --example write_release -- ./fake-release 5000 42
//! cargo run --example lookup -- ./fake-release/LoincTable/Loinc.csv glucose
//! ```
//!
//! Arguments: the directory, then optionally the number of terms (default
//! 1000) and the seed (default 1). Existing release files are replaced.

#![forbid(unsafe_code)]

use loinc_random::{RandomOptions, generate};
use std::error::Error;
use std::path::PathBuf;

fn main() -> Result<(), Box<dyn Error>> {
    const USAGE: &str = "usage: write_release <DIR> [TERMS] [SEED]";
    let mut args = std::env::args().skip(1);
    let dir = PathBuf::from(args.next().ok_or(USAGE)?);
    let terms: usize = args.next().map_or(Ok(1_000), |t| t.parse())?;
    let seed: u64 = args.next().map_or(Ok(1), |s| s.parse())?;

    let release = generate(&RandomOptions::new().with_terms(terms).with_seed(seed))?;
    for path in release.write_release(&dir)? {
        println!("wrote {}", path.display());
    }
    Ok(())
}
