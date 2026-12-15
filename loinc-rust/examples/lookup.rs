//! Look up LOINC codes or search a LOINC table.
//!
//! ```sh
//! cargo run --example lookup -- path/to/Loinc.csv 8480-6
//! cargo run --example lookup -- path/to/Loinc.csv glucose serum
//! ```
//!
//! Download `Loinc.csv` (free, with a LOINC account) from
//! <https://loinc.org/downloads/>.

#![forbid(unsafe_code)]

use loinc_rust::prelude::*;
use std::error::Error;
use std::fs::File;
use std::io::BufReader;

fn main() -> Result<(), Box<dyn Error>> {
    const USAGE: &str = "usage: lookup <Loinc.csv> <code | words...>";
    let mut args = std::env::args().skip(1);
    let path = args.next().ok_or(USAGE)?;
    let query: Vec<String> = args.collect();
    if query.is_empty() {
        return Err(USAGE.into());
    }
    let store = LoincStore::from_reader(BufReader::new(File::open(&path)?))?;
    eprintln!("loaded {} terms from {path}", store.len());

    let terms: Vec<&LoincTerm> = match query.as_slice() {
        [one] if LoincCode::parse_published(one).is_ok() => {
            store.get_str(one).into_iter().collect()
        }
        words => store.search(&words.join(" ")),
    };
    for term in terms {
        println!(
            "{}\t{}\t{}\t{}",
            term.code,
            term.status,
            term.long_common_name,
            term.fully_specified_name()
        );
    }
    Ok(())
}
