//! Command definitions and typed values (spec/11 rules 1 and 2).
use super::render::Format;
use clap::{Arg, ArgAction, ArgMatches, Command, value_parser};
use loinc_core::prelude::*;
use loinc_fake::FakeOptions;
use std::hash::{BuildHasher, Hasher, RandomState};
use std::path::PathBuf;

/// The whole `loinc` command line.
pub(super) fn command() -> Command {
    Command::new("loinc")
        .version(env!("CARGO_PKG_VERSION"))
        .about("LOINC® codes, tables, and fictional test data")
        .long_about(
            "LOINC® codes, tables, and fictional test data.\n\n\
             Validate codes and compute check digits with no data at all; look up, search, \
             filter, and summarize a Loinc.csv you downloaded from https://loinc.org; or \
             generate a fictional, LOINC-shaped release to try everything without one.",
        )
        .after_help(
            "Examples:\n  \
             loinc code 8480-6 LP14082-9\n  \
             loinc check-digit 8480 --prefix LP\n  \
             loinc fake release ./fake --terms 1000\n  \
             loinc search ./fake glucose serum\n  \
             loinc filter ./fake --system Bld --format tsv",
        )
        .subcommand_required(true)
        .arg_required_else_help(true)
        .subcommand(
            Command::new("code")
                .about("Validate LOINC term codes and LP/LA/LL/LG codes")
                .long_about(
                    "Validate LOINC term codes (8480-6) and prefixed codes (LP14082-9). \
                     Prints one line per code: the code, its kind, and 'valid' or why not. \
                     Exits 1 if any code is invalid.",
                )
                .arg(
                    Arg::new("codes")
                        .value_name("CODE")
                        .required(true)
                        .num_args(1..)
                        .help("Codes to check"),
                ),
        )
        .subcommand(
            Command::new("check-digit")
                .about("Compute the mod-10 check digit for item numbers")
                .long_about(
                    "Compute the LOINC mod-10 check digit for item numbers and print each \
                     complete code. With --prefix, the digit covers the prefix letters too \
                     (LOINC Users' Guide Appendix C.2).",
                )
                .arg(
                    Arg::new("items")
                        .value_name("ITEM")
                        .required(true)
                        .num_args(1..)
                        .help("Item numbers, such as 8480"),
                )
                .arg(prefix_arg().help("Build LP/LA/LL/LG codes instead of term codes")),
        )
        .subcommand(
            Command::new("lookup")
                .about("Show every field of terms, by code")
                .arg(table_arg())
                .arg(
                    Arg::new("codes")
                        .value_name("CODE")
                        .required(true)
                        .num_args(1..)
                        .help("Term codes to look up"),
                )
                .arg(format_arg()),
        )
        .subcommand(
            Command::new("search")
                .about("Find terms matching every word (code, names, synonyms, component)")
                .arg(table_arg())
                .arg(
                    Arg::new("words")
                        .value_name("WORD")
                        .required(true)
                        .num_args(1..)
                        .help("Words that must all match, ignoring case"),
                )
                .arg(limit_arg())
                .arg(format_arg()),
        )
        .subcommand(
            Command::new("filter")
                .about("List terms by axis value, class, or status")
                .long_about(
                    "List terms whose values match every option given, ignoring ASCII case \
                     (spec/06 rule 5). With no options, lists every term.",
                )
                .arg(table_arg())
                .args(Axis::ALL.map(|axis| {
                    Arg::new(axis.name())
                        .long(axis.name())
                        .value_name("VALUE")
                        .help(match axis {
                            Axis::Component => "COMPONENT, such as Glucose",
                            Axis::Property => "PROPERTY, such as MCnc",
                            Axis::Time => "TIME_ASPCT, such as Pt",
                            Axis::System => "SYSTEM, such as Ser/Plas",
                            Axis::Scale => "SCALE_TYP, such as Qn",
                            Axis::Method => "METHOD_TYP; an empty value matches terms without one",
                        })
                }))
                .arg(
                    Arg::new("class")
                        .long("class")
                        .value_name("CLASS")
                        .help("CLASS, such as CHEM"),
                )
                .arg(
                    Arg::new("status")
                        .long("status")
                        .value_name("STATUS")
                        .value_parser(Status::ALL.map(Status::code))
                        .ignore_case(true)
                        .help("STATUS"),
                )
                .arg(limit_arg())
                .arg(format_arg()),
        )
        .subcommand(
            Command::new("stats")
                .about("Count terms by status, class type, scale, and class")
                .arg(table_arg()),
        )
        .subcommand(fake_command())
}

/// `loinc fake` and its three subcommands.
pub(super) fn fake_command() -> Command {
    Command::new("fake")
        .about("Generate fictional, LOINC-shaped codes, tables, and releases")
        .long_about(
            "Generate fictional, LOINC-shaped data (spec/10). Each run picks a random seed and \
             says which; --seed with the same options repeats that run exactly, on any \
             computer. Every item number is in 9000000..=9999999, which LOINC has never \
             assigned, and every term carries the synonym 'Synthetic'. Never use it for \
             patient care.",
        )
        .subcommand_required(true)
        .arg_required_else_help(true)
        .subcommand(
            Command::new("codes")
                .about("Print distinct fictional codes, one per line")
                .arg(
                    Arg::new("count")
                        .long("count")
                        .short('n')
                        .value_name("N")
                        .value_parser(value_parser!(usize))
                        .default_value("10")
                        .help("How many codes"),
                )
                .arg(prefix_arg().help("Print LP/LA/LL/LG codes instead of term codes"))
                .arg(seed_arg()),
        )
        .subcommand(
            Command::new("table")
                .about("Print (or write) a fictional Loinc.csv")
                .args(generation_args())
                .arg(
                    Arg::new("output")
                        .long("output")
                        .short('o')
                        .value_name("FILE")
                        .help("Write to FILE instead of stdout"),
                )
                .arg(force_arg().help("Replace FILE if it exists")),
        )
        .subcommand(
            Command::new("release")
                .about("Write a fictional release directory: Loinc.csv, Part and answer files")
                .arg(
                    Arg::new("dir")
                        .value_name("DIR")
                        .required(true)
                        .help("The directory to write"),
                )
                .args(generation_args())
                .arg(
                    Arg::new("answer-lists")
                        .long("answer-lists")
                        .value_name("N")
                        .value_parser(value_parser!(usize))
                        .default_value("8")
                        .help("How many answer lists to make and bind to ordinal terms"),
                )
                .arg(force_arg().help("Write even if DIR is not empty, replacing release files")),
        )
}

fn table_arg() -> Arg {
    Arg::new("table")
        .value_name("TABLE")
        .required(true)
        .help("Loinc.csv, or a release directory holding LoincTable/Loinc.csv")
}

fn format_arg() -> Arg {
    Arg::new("format")
        .long("format")
        .short('f')
        .value_name("FORMAT")
        .value_parser(["text", "tsv", "json"])
        .default_value("text")
        .help("Output format")
}

fn limit_arg() -> Arg {
    Arg::new("limit")
        .long("limit")
        .value_name("N")
        .value_parser(value_parser!(usize))
        .default_value("0")
        .help("Print at most N terms (0: all)")
}

fn prefix_arg() -> Arg {
    Arg::new("prefix")
        .long("prefix")
        .value_name("PREFIX")
        .value_parser(CodePrefix::ALL.map(CodePrefix::as_str))
        .ignore_case(true)
}

fn force_arg() -> Arg {
    Arg::new("force").long("force").action(ArgAction::SetTrue)
}

fn seed_arg() -> Arg {
    Arg::new("seed")
        .long("seed")
        .value_name("SEED")
        .value_parser(value_parser!(u64))
        .help("Repeat a run exactly: its seed, with the same options [default: random]")
}

/// The options `fake table` and `fake release` share.
fn generation_args() -> [Arg; 4] {
    let percent = |name: &'static str, default: &'static str, help: &'static str| {
        Arg::new(name)
            .long(name)
            .value_name("PERCENT")
            .value_parser(value_parser!(u8).range(0..=100))
            .default_value(default)
            .help(help)
    };
    [
        Arg::new("terms")
            .long("terms")
            .short('n')
            .value_name("N")
            .value_parser(value_parser!(usize))
            .default_value("100")
            .help("How many terms"),
        seed_arg(),
        percent(
            "method-percent",
            "30",
            "Percentage of terms that name a method",
        ),
        percent(
            "inactive-percent",
            "10",
            "Percentage of terms that are not ACTIVE",
        ),
    ]
}

// Reading matched arguments back out. Every argument read here is declared
// above, either required or with a default, so the fallbacks never apply;
// they exist so that a mismatch is a wrong value, never a panic.

pub(super) fn text(m: &ArgMatches, id: &str) -> String {
    m.get_one::<String>(id)
        .map_or_else(String::new, String::clone)
}

pub(super) fn strings(m: &ArgMatches, id: &str) -> Vec<String> {
    m.get_many::<String>(id)
        .map_or_else(Vec::new, |v| v.cloned().collect())
}

pub(super) fn table(m: &ArgMatches) -> PathBuf {
    PathBuf::from(text(m, "table"))
}

pub(super) fn output(m: &ArgMatches) -> Option<PathBuf> {
    m.get_one::<String>("output").map(PathBuf::from)
}

pub(super) fn prefix(m: &ArgMatches) -> Option<CodePrefix> {
    m.get_one::<String>("prefix")
        .and_then(|p| p.to_ascii_uppercase().parse().ok())
}

pub(super) fn count(m: &ArgMatches) -> usize {
    m.get_one::<usize>("count").copied().unwrap_or(10)
}

pub(super) fn limit(m: &ArgMatches) -> usize {
    m.get_one::<usize>("limit").copied().unwrap_or(0)
}

/// A seed for a `fake` run without `--seed`. The standard library keys each
/// `RandomState` from the operating system's randomness. Half of the hash
/// keeps the seed short enough to type (spec/11 rule 10).
pub(super) fn random_seed() -> u64 {
    RandomState::new().build_hasher().finish() >> 32
}

pub(super) fn format(m: &ArgMatches) -> Format {
    match m.get_one::<String>("format").map(String::as_str) {
        Some("tsv") => Format::Tsv,
        Some("json") => Format::Json,
        _ => Format::Text,
    }
}

pub(super) fn fake_options(m: &ArgMatches, seed: u64) -> FakeOptions {
    let defaults = FakeOptions::default();
    let mut options = FakeOptions::new()
        .with_seed(seed)
        .with_terms(
            m.get_one::<usize>("terms")
                .copied()
                .unwrap_or(defaults.terms),
        )
        .with_method_percent(
            m.get_one::<u8>("method-percent")
                .copied()
                .unwrap_or(defaults.method_percent),
        )
        .with_inactive_percent(
            m.get_one::<u8>("inactive-percent")
                .copied()
                .unwrap_or(defaults.inactive_percent),
        );
    // `fake table` writes no answer files, so it makes no lists.
    options = options.with_answer_lists(
        m.try_get_one::<usize>("answer-lists")
            .ok()
            .flatten()
            .copied()
            .unwrap_or(0),
    );
    options
}
