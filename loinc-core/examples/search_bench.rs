//! Measure `LoincStore` load and query times, and compare plain search with
//! a `SearchIndex` (task T7 in spec/lessons/ferrohealth).
//!
//! ```sh
//! cargo run --release --example search_bench                       # synthetic table
//! cargo run --release --example search_bench -- path/to/Loinc.csv  # a real release
//! cargo run --release --example search_bench -- --no-index         # skip the index (for memory comparison)
//! ```
//!
//! For peak memory on macOS, wrap it: `/usr/bin/time -l target/release/examples/search_bench`.
//! The synthetic table is generated, not LOINC content: it only has a
//! release's size and shape.

#![forbid(unsafe_code)]

use loinc_core::prelude::*;
use std::error::Error;
use std::fmt::Write as _;
use std::fs::File;
use std::io::{BufReader, Read};
use std::time::{Duration, Instant};

const SYNTHETIC_TERMS: u32 = 110_000;
const REPEATS: u32 = 20;
const LOOKUPS: u32 = 10_000;

/// Queries covering spec/06 rule 3: whole words, multiword, mixed case,
/// mid-word fragments, a synonym, a code, short words, and no match.
const QUERIES: [&str; 12] = [
    "glucose",
    "glucose serum",
    "GLUCOSE Urine",
    "ose ser",
    "hemoglobin a1c",
    "haemoglobin",
    "8480-6",
    "bp",
    "na",
    "systolic blood pressure",
    "zzzz-no-match",
    "",
];

struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        self.0.checked_shr(33).unwrap_or(0)
    }

    fn below(&mut self, n: usize) -> usize {
        let n64 = u64::try_from(n).unwrap_or(1).max(1);
        usize::try_from(self.next().checked_rem(n64).unwrap_or(0)).unwrap_or(0)
    }

    fn pick<'a>(&mut self, items: &[&'a str]) -> &'a str {
        let i = self.below(items.len());
        items.get(i).copied().unwrap_or("")
    }

    /// A made-up word, for the long tail of a real vocabulary.
    fn word(&mut self) -> String {
        const SYLLABLES: [&str; 16] = [
            "ka", "lo", "mi", "ne", "ro", "sa", "ti", "vu", "zen", "dor", "phe", "nyl", "ox",
            "ide", "ase", "ine",
        ];
        let count = self.below(3).checked_add(2).unwrap_or(2);
        (0..count).map(|_| self.pick(&SYLLABLES)).collect()
    }
}

fn synthetic_table(terms: u32) -> Result<String, Box<dyn Error>> {
    const COMPONENTS: [&str; 16] = [
        "Glucose",
        "Hemoglobin",
        "Hemoglobin A1c",
        "Sodium",
        "Potassium",
        "Creatinine",
        "Cholesterol",
        "Albumin",
        "Bilirubin",
        "Calcium",
        "Troponin I",
        "Lactate",
        "Heart rate",
        "Intravascular systolic",
        "Body temperature",
        "Oxygen saturation",
    ];
    const PROPERTIES: [&str; 6] = ["MCnc", "SCnc", "NRat", "ACnc", "Pres", "Temp"];
    const TIMES: [&str; 3] = ["Pt", "24H", "8H"];
    const SYSTEMS: [&str; 6] = ["Ser/Plas", "Bld", "Urine", "Arterial system", "CSF", "XXX"];
    const SCALES: [&str; 4] = ["Qn", "Ord", "Nom", "Nar"];
    const METHODS: [&str; 5] = ["", "", "Test strip", "Automated count", "Immunoassay"];
    const CLASSES: [&str; 6] = ["CHEM", "HEM/BC", "UA", "DRUG/TOX", "MICRO", "BP.ATOM"];
    const SYNONYMS: [&str; 6] = ["Haemoglobin", "Gluc", "BP", "Na", "Serum, plasma", "SBP"];
    let mut rng = Rng(0x5eed);
    let mut csv = String::from(
        "\"LOINC_NUM\",\"COMPONENT\",\"PROPERTY\",\"TIME_ASPCT\",\"SYSTEM\",\"SCALE_TYP\",\"METHOD_TYP\",\"CLASS\",\"CLASSTYPE\",\"STATUS\",\"LONG_COMMON_NAME\",\"SHORTNAME\",\"RELATEDNAMES2\"\n",
    );
    for item in 1..=terms {
        let code = LoincCode::from_item(item)?;
        let component = if rng.below(3) == 0 {
            format!("{} {}", rng.word(), rng.word())
        } else {
            rng.pick(&COMPONENTS).to_owned()
        };
        let property = rng.pick(&PROPERTIES);
        let system = rng.pick(&SYSTEMS);
        let method = rng.pick(&METHODS);
        let by = if method.is_empty() {
            String::new()
        } else {
            format!(" by {method}")
        };
        let name = format!("{component} [{property}] in {system}{by}");
        let short = format!("{} {}", component.split(' ').next().unwrap_or(""), property);
        let related = format!("{}; {}; {}", rng.pick(&SYNONYMS), rng.word(), rng.word());
        writeln!(
            csv,
            "\"{code}\",\"{component}\",\"{property}\",\"{}\",\"{system}\",\"{}\",\"{method}\",\"{}\",\"1\",\"ACTIVE\",\"{name}\",\"{short}\",\"{related}\"",
            rng.pick(&TIMES),
            rng.pick(&SCALES),
            rng.pick(&CLASSES),
        )?;
    }
    Ok(csv)
}

/// The average of `total` over `count` runs.
fn per(total: Duration, count: u32) -> Duration {
    total.checked_div(count.max(1)).unwrap_or(total)
}

// spec/06 rule 4. Never time an empty sample.
fn validate_sample(count: usize) -> Result<u32, Box<dyn Error>> {
    if count == 0 {
        return Err("no terms in release".into());
    }
    Ok(u32::try_from(count)?)
}

fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let with_index = !args.iter().any(|a| a == "--no-index");
    let path = args.iter().find(|a| !a.starts_with("--"));

    let (source, text) = match path {
        Some(path) => {
            let mut text = String::new();
            BufReader::new(File::open(path)?).read_to_string(&mut text)?;
            (path.clone(), text)
        }
        None => (
            format!("synthetic, {SYNTHETIC_TERMS} terms"),
            synthetic_table(SYNTHETIC_TERMS)?,
        ),
    };
    println!("source: {source} ({} bytes)", text.len());
    println!(
        "build: {}",
        if cfg!(debug_assertions) {
            "debug"
        } else {
            "release"
        }
    );

    let start = Instant::now();
    let store = LoincStore::from_reader(text.as_bytes())?;
    println!("load: {:?} for {} terms", start.elapsed(), store.len());
    drop(text);

    let codes: Vec<LoincCode> = store.iter().map(|t| t.code).collect();
    let mut rng = Rng(7);
    let lookups: Vec<String> = (0..LOOKUPS)
        .filter_map(|_| codes.get(rng.below(codes.len())).map(ToString::to_string))
        .collect();
    let sampled = validate_sample(lookups.len())?;
    let start = Instant::now();
    let found = lookups
        .iter()
        .filter(|c| store.get_str(c).is_some())
        .count();
    let elapsed = start.elapsed();
    if found != lookups.len() || sampled != LOOKUPS {
        return Err("lookup sample incomplete".into());
    }
    println!(
        "get_str: {:?} per lookup ({found} of {sampled} found)",
        per(elapsed, sampled)
    );

    let start = Instant::now();
    let glucose = store.with_part(Axis::Component, "glucose").len();
    println!(
        "with_part(Component, glucose): {:?}, {glucose} terms",
        start.elapsed()
    );
    let start = Instant::now();
    let chem = store.in_class("chem").len();
    println!("in_class(chem): {:?}, {chem} terms", start.elapsed());

    let index = if with_index {
        let start = Instant::now();
        let index = store.search_index();
        println!("search_index build: {:?}", start.elapsed());
        Some(index)
    } else {
        None
    };

    println!();
    println!(
        "{:<26} {:>8} {:>12} {:>12}  same",
        "query", "results", "scan", "index"
    );
    let mut all_same = true;
    for query in QUERIES {
        let start = Instant::now();
        let mut scanned = Vec::new();
        for _ in 0..REPEATS {
            scanned = store.search(query);
        }
        let scan = per(start.elapsed(), REPEATS);
        let (indexed, same) = match &index {
            Some(index) => {
                let start = Instant::now();
                let mut hits = Vec::new();
                for _ in 0..REPEATS {
                    hits = index.search(query);
                }
                let time = per(start.elapsed(), REPEATS);
                let same = hits.len() == scanned.len()
                    && hits.iter().zip(&scanned).all(|(a, b)| a.code == b.code);
                all_same = all_same && same;
                (format!("{time:?}"), if same { "yes" } else { "NO" })
            }
            None => ("-".to_owned(), "-"),
        };
        println!(
            "{:<26} {:>8} {:>12} {:>12}  {same}",
            format!("{query:?}"),
            scanned.len(),
            format!("{scan:?}"),
            indexed
        );
    }
    if !all_same {
        return Err("the index returned different results from the scan".into());
    }
    Ok(())
}

#[test]
fn benchmark_requires_work() {
    // spec/06 rule 4
    assert!(validate_sample(0).is_err());
    assert_eq!(validate_sample(10_000).ok(), Some(LOOKUPS));
}
