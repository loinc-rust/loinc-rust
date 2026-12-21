//! The `loinc` command line for LOINC® (spec/11).
//!
//! Installing this crate (`cargo install loinc-cli`) installs one binary,
//! **`loinc`**. Its subcommands:
//!
//! | Subcommand | What it does | Needs a LOINC table? |
//! |---|---|---|
//! | `code <CODE>...` | validate term codes and LP/LA/LL/LG codes | no |
//! | `check-digit <ITEM>... [--prefix LP]` | compute the mod-10 check digit | no |
//! | `lookup <TABLE> <CODE>...` | show every field of some terms | yes |
//! | `search <TABLE> <WORD>...` | terms matching every word | yes |
//! | `filter <TABLE> [--component V] [--system V] ...` | terms by axis, class, status | yes |
//! | `stats <TABLE>` | counts by status, class type, scale, class | yes |
//! | `random codes [--count N] [--prefix LP]` | fictional codes | no |
//! | `random table [--terms N] [--output FILE]` | a fictional `Loinc.csv` | no |
//! | `random release <DIR> [--terms N]` | a fictional release directory | no |
//!
//! `TABLE` is a `Loinc.csv` file, or a release directory holding
//! `LoincTable/Loinc.csv` (or `Loinc.csv`). `loinc help <SUBCOMMAND>` (or
//! `loinc <SUBCOMMAND> --help`) describes each one's arguments and defaults.
//!
//! # Try it without a LOINC account
//!
//! ```sh
//! loinc random release ./fake --terms 2000 --seed 7   # fictional, deterministic
//! loinc stats ./fake
//! loinc search ./fake glucose serum
//! loinc filter ./fake --system Urine --scale Ord --format tsv
//! loinc lookup ./fake "$(loinc random codes --count 1 --seed 7)"   # usually not found: a new code
//! ```
//!
//! # Design
//!
//! This crate is a thin presentation layer over `loinc-rust` and
//! `loinc-random`: every subcommand is a few lines of formatting around
//! library calls, and new domain logic belongs in those crates.
//!
//! Argument parsing uses [clap](https://docs.rs/clap)'s builder API, the
//! workspace's one external dependency (spec/11 rule 1), with default
//! features off and no derive macros, so it pulls in no proc-macro crates.
//!
//! [`run`] is the single entry point. It returns the output as a `String`
//! instead of printing, so every subcommand is testable without spawning the
//! binary:
//!
//! ```
//! let args = ["code".to_owned(), "8480-6".to_owned()];
//! let output = loinc_cli::run(&args)?;
//! assert_eq!(output, "8480-6\tterm\tvalid\n");
//!
//! // Argument errors come back as CliError::Usage with exit status 2.
//! let error = loinc_cli::run(&["code".to_owned()]).unwrap_err();
//! assert_eq!(error.exit_code(), loinc_cli::EXIT_USAGE);
//! # Ok::<(), loinc_cli::CliError>(())
//! ```
//!
//! # Trademarks and copyright
//!
//! LOINC® is a registered United States trademark of Regenstrief Institute,
//! Inc. LOINC content is copyright © Regenstrief Institute, Inc. and the
//! Logical Observation Identifiers Names and Codes (LOINC) Committee and is
//! available at no cost under the license at <https://loinc.org/license>.
//! This project is an independent work: it is not affiliated with, endorsed
//! by, or certified by Regenstrief Institute, and it ships no LOINC content.

#![forbid(unsafe_code)]

mod json;

use clap::error::ErrorKind;
use clap::{Arg, ArgAction, ArgMatches, Command, value_parser};
use loinc_random::{LOINC_TABLE_PATH, RandomError, RandomOptions, generate};
use loinc_rust::prelude::*;
use std::collections::BTreeMap;
use std::error::Error;
use std::fmt::{self, Write as _};
use std::fs::{self, File};
use std::io::{self, BufReader};
use std::path::{Path, PathBuf};

/// Exit status for success (spec/11 rule 3).
pub const EXIT_OK: u8 = 0;
/// Exit status when a command ran but failed: an invalid code, a code not
/// in the table, an unreadable file (spec/11 rule 3).
pub const EXIT_FAILURE: u8 = 1;
/// Exit status for a usage error: unknown subcommand, missing or malformed
/// argument (spec/11 rule 3).
pub const EXIT_USAGE: u8 = 2;

/// Why a command did not succeed. [`CliError::exit_code`] and
/// [`CliError::into_parts`] turn it into what the binary prints and returns.
#[derive(Debug)]
#[non_exhaustive]
pub enum CliError {
    /// The arguments were wrong. Holds clap's message, which already names
    /// the problem and shows the usage line.
    Usage(String),
    /// The command ran and produced a report, but found problems, such as
    /// invalid codes or codes missing from the table. The report still goes
    /// to stdout; the message goes to stderr (spec/11 rule 4).
    Failed {
        /// What the command printed for the inputs that succeeded.
        report: String,
        /// One line saying what failed.
        message: String,
    },
    /// A file or directory could not be read or written.
    Io {
        /// The path involved.
        path: PathBuf,
        /// The underlying error.
        source: io::Error,
    },
    /// A LOINC table could not be read (spec/05).
    Table {
        /// The table's path.
        path: PathBuf,
        /// The reader's error, naming the line and column.
        source: TableError,
    },
    /// A directory holds no LOINC table.
    NoTable {
        /// The directory searched.
        path: PathBuf,
    },
    /// `random release` refused to write into a non-empty directory.
    NotEmpty {
        /// The directory.
        path: PathBuf,
    },
    /// Fictional data could not be generated (spec/10 rule 3).
    Random(RandomError),
}

impl CliError {
    /// The process exit status for this error: [`EXIT_USAGE`] for
    /// [`CliError::Usage`], [`EXIT_FAILURE`] for everything else.
    #[must_use]
    pub const fn exit_code(&self) -> u8 {
        match self {
            Self::Usage(_) => EXIT_USAGE,
            _ => EXIT_FAILURE,
        }
    }

    /// Split into `(stdout, stderr, exit status)`, as the binary prints them.
    ///
    /// ```
    /// let error = loinc_cli::run(&["code".into(), "8480-6".into(), "8480-5".into()]).unwrap_err();
    /// let (stdout, stderr, status) = error.into_parts();
    /// assert!(stdout.starts_with("8480-6\tterm\tvalid\n"));
    /// assert_eq!(stderr, "error: 1 of 2 codes is not valid\n");
    /// assert_eq!(status, loinc_cli::EXIT_FAILURE);
    /// ```
    #[must_use]
    pub fn into_parts(self) -> (String, String, u8) {
        let code = self.exit_code();
        match self {
            Self::Usage(message) => (String::new(), message, code),
            Self::Failed { report, message } => (report, format!("error: {message}\n"), code),
            other => (String::new(), format!("error: {other}\n"), code),
        }
    }
}

impl fmt::Display for CliError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Usage(message) => f.write_str(message.trim_end()),
            Self::Failed { message, .. } => f.write_str(message),
            Self::Io { path, source } => write!(f, "{}: {source}", path.display()),
            Self::Table { path, source } => write!(f, "{}: {source}", path.display()),
            Self::NoTable { path } => write!(
                f,
                "{}: no {LOINC_TABLE_PATH} or Loinc.csv in this directory",
                path.display()
            ),
            Self::NotEmpty { path } => write!(
                f,
                "{} is not empty; pass --force to write into it anyway",
                path.display()
            ),
            Self::Random(e) => e.fmt(f),
        }
    }
}

impl Error for CliError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Io { source, .. } => Some(source),
            Self::Table { source, .. } => Some(source),
            Self::Random(e) => Some(e),
            _ => None,
        }
    }
}

impl From<RandomError> for CliError {
    fn from(e: RandomError) -> Self {
        Self::Random(e)
    }
}

/// Run the command line on `args` (without the program name) and return
/// what it prints on success. `--help` and `--version` succeed with their
/// text.
///
/// ```
/// let out = loinc_cli::run(&["check-digit".into(), "8480".into()])?;
/// assert_eq!(out, "8480-6\n");
///
/// let out = loinc_cli::run(&["random".into(), "codes".into(), "--count".into(), "2".into()])?;
/// assert_eq!(out.lines().count(), 2);
///
/// let help = loinc_cli::run(&["--help".into()])?;
/// assert!(help.contains("Usage: loinc"));
/// # Ok::<(), loinc_cli::CliError>(())
/// ```
///
/// # Errors
///
/// See [`CliError`].
pub fn run(args: &[String]) -> Result<String, CliError> {
    let matches = match command()
        .try_get_matches_from(std::iter::once("loinc").chain(args.iter().map(String::as_str)))
    {
        Ok(matches) => matches,
        Err(e) => {
            return match e.kind() {
                ErrorKind::DisplayHelp | ErrorKind::DisplayVersion => Ok(e.to_string()),
                _ => Err(CliError::Usage(e.to_string())),
            };
        }
    };
    match matches.subcommand() {
        Some(("code", m)) => cmd_code(&strings(m, "codes")),
        Some(("check-digit", m)) => cmd_check_digit(&strings(m, "items"), prefix(m)),
        Some(("lookup", m)) => cmd_lookup(&table(m), &strings(m, "codes"), format(m)),
        Some(("search", m)) => cmd_search(&table(m), &strings(m, "words"), limit(m), format(m)),
        Some(("filter", m)) => cmd_filter(&table(m), &Filter::from_matches(m), limit(m), format(m)),
        Some(("stats", m)) => cmd_stats(&table(m)),
        Some(("random", m)) => match m.subcommand() {
            Some(("codes", r)) => cmd_random_codes(count(r), prefix(r), seed(r)),
            Some(("table", r)) => cmd_random_table(&random_options(r), output(r).as_deref()),
            Some(("release", r)) => cmd_random_release(
                &random_options(r),
                &PathBuf::from(text(r, "dir")),
                r.get_flag("force"),
            ),
            _ => Err(CliError::Usage(random_command().render_help().to_string())),
        },
        _ => Err(CliError::Usage(command().render_help().to_string())),
    }
}

// ---------------------------------------------------------------------------
// The command line definition (spec/11 rule 2).

/// The whole `loinc` command line.
fn command() -> Command {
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
             loinc random release ./fake --terms 1000\n  \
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
        .subcommand(random_command())
}

/// `loinc random` and its three subcommands.
fn random_command() -> Command {
    Command::new("random")
        .about("Generate fictional, LOINC-shaped codes, tables, and releases")
        .long_about(
            "Generate fictional, LOINC-shaped data (spec/10). Output is deterministic: the \
             same options and seed give the same output everywhere. Every item number is in \
             9000000..=9999999, which LOINC has never assigned, and every term carries the \
             synonym 'Synthetic'. Never use it for patient care.",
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
                ),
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
                .arg(
                    Arg::new("force")
                        .long("force")
                        .action(ArgAction::SetTrue)
                        .help("Write even if DIR is not empty, replacing release files"),
                ),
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

fn seed_arg() -> Arg {
    Arg::new("seed")
        .long("seed")
        .value_name("SEED")
        .value_parser(value_parser!(u64))
        .default_value("1")
        .help("Random seed; the same seed gives the same output")
}

/// The options `random table` and `random release` share.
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

// ---------------------------------------------------------------------------
// Reading matched arguments back out. Every argument read here is declared
// above, either required or with a default, so the fallbacks never apply;
// they exist so that a mismatch is a wrong value, never a panic.

fn text(m: &ArgMatches, id: &str) -> String {
    m.get_one::<String>(id)
        .map_or_else(String::new, String::clone)
}

fn strings(m: &ArgMatches, id: &str) -> Vec<String> {
    m.get_many::<String>(id)
        .map_or_else(Vec::new, |v| v.cloned().collect())
}

fn table(m: &ArgMatches) -> PathBuf {
    PathBuf::from(text(m, "table"))
}

fn output(m: &ArgMatches) -> Option<PathBuf> {
    m.get_one::<String>("output").map(PathBuf::from)
}

fn prefix(m: &ArgMatches) -> Option<CodePrefix> {
    m.get_one::<String>("prefix")
        .and_then(|p| p.to_ascii_uppercase().parse().ok())
}

fn count(m: &ArgMatches) -> usize {
    m.get_one::<usize>("count").copied().unwrap_or(10)
}

fn limit(m: &ArgMatches) -> usize {
    m.get_one::<usize>("limit").copied().unwrap_or(0)
}

fn seed(m: &ArgMatches) -> u64 {
    m.get_one::<u64>("seed").copied().unwrap_or(1)
}

fn format(m: &ArgMatches) -> Format {
    match m.get_one::<String>("format").map(String::as_str) {
        Some("tsv") => Format::Tsv,
        Some("json") => Format::Json,
        _ => Format::Text,
    }
}

fn random_options(m: &ArgMatches) -> RandomOptions {
    let defaults = RandomOptions::default();
    let mut options = RandomOptions::new()
        .with_seed(seed(m))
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
    // `random table` writes no answer files, so it makes no lists.
    options = options.with_answer_lists(
        m.try_get_one::<usize>("answer-lists")
            .ok()
            .flatten()
            .copied()
            .unwrap_or(0),
    );
    options
}

// ---------------------------------------------------------------------------
// Subcommands.

/// `loinc code`: one line per code, `CODE<TAB>KIND<TAB>RESULT` (spec/11 rule 5).
fn cmd_code(codes: &[String]) -> Result<String, CliError> {
    let mut report = String::new();
    let mut invalid = 0_usize;
    for code in codes {
        let (kind, result, ok) = check_code(code);
        let _ = writeln!(report, "{code}\t{kind}\t{result}");
        if !ok {
            invalid = invalid.checked_add(1).unwrap_or(invalid);
        }
    }
    if invalid == 0 {
        Ok(report)
    } else {
        Err(CliError::Failed {
            report,
            message: format!(
                "{invalid} of {} {} not valid",
                codes.len(),
                if codes.len() == 1 {
                    "code is"
                } else if invalid == 1 {
                    "codes is"
                } else {
                    "codes are"
                }
            ),
        })
    }
}

/// The kind of a code and whether it is valid, as `(kind, result, ok)`.
fn check_code(code: &str) -> (&'static str, String, bool) {
    let starts_with_prefix = CodePrefix::ALL.iter().any(|p| code.starts_with(p.as_str()));
    if starts_with_prefix || code.starts_with(|c: char| c.is_ascii_alphabetic()) {
        return match PrefixedCode::parse(code) {
            Ok(p) if p.has_valid_check_digit() => {
                (prefix_kind(p.prefix()), "valid".to_owned(), true)
            }
            Ok(p) => {
                let expected =
                    PrefixedCode::from_item(p.prefix(), p.item()).map(PrefixedCode::check_digit);
                let result = match expected {
                    Ok(d) => format!("invalid: check digit is {}, expected {d}", p.check_digit()),
                    Err(e) => format!("invalid: {e}"),
                };
                (prefix_kind(p.prefix()), result, false)
            }
            Err(e) => ("-", format!("invalid: {e}"), false),
        };
    }
    match LoincCode::parse_published(code) {
        Ok(c) if c.is_published_exception() => (
            "term",
            "valid: published exception to the check digit rule (LOINC Users' Guide Appendix C.1)"
                .to_owned(),
            true,
        ),
        Ok(_) => ("term", "valid".to_owned(), true),
        Err(e) => ("term", format!("invalid: {e}"), false),
    }
}

const fn prefix_kind(prefix: CodePrefix) -> &'static str {
    match prefix {
        CodePrefix::Part => "part",
        CodePrefix::Answer => "answer",
        CodePrefix::AnswerList => "answer list",
        CodePrefix::Group => "group",
    }
}

/// `loinc check-digit`: one complete code per item.
fn cmd_check_digit(items: &[String], prefix: Option<CodePrefix>) -> Result<String, CliError> {
    let mut report = String::new();
    let mut errors = Vec::new();
    for item in items {
        let built = loinc_rust::code::check_digit(item).and_then(|digit| match prefix {
            None => Ok(format!("{item}-{digit}")),
            Some(prefix) => {
                let number = item
                    .parse::<u32>()
                    .map_err(|_| CodeError::TooLong { digits: item.len() })?;
                PrefixedCode::from_item(prefix, number).map(|c| c.to_string())
            }
        });
        match built {
            Ok(code) => {
                let _ = writeln!(report, "{code}");
            }
            Err(e) => errors.push(format!("{item:?}: {e}")),
        }
    }
    if errors.is_empty() {
        Ok(report)
    } else {
        Err(CliError::Failed {
            report,
            message: errors.join("; "),
        })
    }
}

/// Find the table file for a `TABLE` argument.
fn table_file(path: &Path) -> Result<PathBuf, CliError> {
    if !path.is_dir() {
        return Ok(path.to_path_buf());
    }
    [LOINC_TABLE_PATH, "Loinc.csv"]
        .iter()
        .map(|relative| path.join(relative))
        .find(|candidate| candidate.is_file())
        .ok_or_else(|| CliError::NoTable {
            path: path.to_path_buf(),
        })
}

/// Load a whole table into a store.
fn load(path: &Path) -> Result<LoincStore, CliError> {
    let path = table_file(path)?;
    let file = File::open(&path).map_err(|source| CliError::Io {
        path: path.clone(),
        source,
    })?;
    LoincStore::from_reader(BufReader::new(file)).map_err(|source| CliError::Table { path, source })
}

/// `loinc lookup`: the terms found, then an error naming any that were not.
fn cmd_lookup(path: &Path, codes: &[String], format: Format) -> Result<String, CliError> {
    let store = load(path)?;
    let mut found = Vec::new();
    let mut missing = Vec::new();
    for code in codes {
        match store.get_str(code) {
            Some(term) => found.push(term),
            None => missing.push(code.as_str()),
        }
    }
    let report = render(&found, format, true);
    if missing.is_empty() {
        Ok(report)
    } else {
        Err(CliError::Failed {
            report,
            message: format!("not in the table: {}", missing.join(", ")),
        })
    }
}

/// `loinc search` (spec/06 rule 3).
fn cmd_search(
    path: &Path,
    words: &[String],
    limit: usize,
    format: Format,
) -> Result<String, CliError> {
    let store = load(path)?;
    let terms = store.search(&words.join(" "));
    Ok(render(&limited(terms, limit), format, false))
}

/// The values `loinc filter` matches on.
#[derive(Debug, Default)]
struct Filter {
    axes: Vec<(Axis, String)>,
    class: Option<String>,
    status: Option<Status>,
}

impl Filter {
    fn from_matches(m: &ArgMatches) -> Self {
        Self {
            axes: Axis::ALL
                .into_iter()
                .filter_map(|axis| Some((axis, m.get_one::<String>(axis.name())?.clone())))
                .collect(),
            class: m.get_one::<String>("class").cloned(),
            status: m
                .get_one::<String>("status")
                .and_then(|s| s.to_ascii_uppercase().parse().ok()),
        }
    }

    /// Whether a term matches every value given (spec/06 rule 5).
    fn matches(&self, term: &LoincTerm) -> bool {
        self.axes.iter().all(|(axis, value)| {
            term.parts
                .get(*axis)
                .unwrap_or("")
                .eq_ignore_ascii_case(value.trim())
        }) && self
            .class
            .as_ref()
            .is_none_or(|c| term.class.eq_ignore_ascii_case(c.trim()))
            && self.status.is_none_or(|s| term.status == s)
    }
}

/// `loinc filter`: terms in code order (spec/06 rule 1).
fn cmd_filter(
    path: &Path,
    filter: &Filter,
    limit: usize,
    format: Format,
) -> Result<String, CliError> {
    let store = load(path)?;
    let terms: Vec<&LoincTerm> = store.iter().filter(|t| filter.matches(t)).collect();
    Ok(render(&limited(terms, limit), format, false))
}

fn limited(mut terms: Vec<&LoincTerm>, limit: usize) -> Vec<&LoincTerm> {
    if limit > 0 {
        terms.truncate(limit);
    }
    terms
}

/// `loinc stats`: counts, in a fixed order so output is stable.
fn cmd_stats(path: &Path) -> Result<String, CliError> {
    let store = load(path)?;
    let mut status: BTreeMap<Status, usize> = BTreeMap::new();
    let mut class_type: BTreeMap<ClassType, usize> = BTreeMap::new();
    let mut scale: BTreeMap<Scale, usize> = BTreeMap::new();
    let mut class: BTreeMap<&str, usize> = BTreeMap::new();
    let mut with_method = 0_usize;
    let bump = |n: &mut usize| *n = n.checked_add(1).unwrap_or(*n);
    for t in store.iter() {
        bump(status.entry(t.status).or_insert(0));
        bump(class_type.entry(t.class_type).or_insert(0));
        bump(scale.entry(t.parts.scale).or_insert(0));
        bump(class.entry(t.class.as_str()).or_insert(0));
        if t.parts.method.is_some() {
            bump(&mut with_method);
        }
    }
    let mut out = String::new();
    let _ = writeln!(out, "terms: {}", store.len());
    let _ = writeln!(out, "with a method: {with_method}");
    out.push_str("status:\n");
    for (k, n) in &status {
        let _ = writeln!(out, "  {:<12} {n}", k.code());
    }
    out.push_str("class type:\n");
    for (k, n) in &class_type {
        let _ = writeln!(out, "  {} {:<20} {n}", k.code(), class_type_name(*k));
    }
    out.push_str("scale:\n");
    for (k, n) in &scale {
        let _ = writeln!(out, "  {:<12} {n}", k.code());
    }
    // Most common classes first; ties alphabetically.
    let mut classes: Vec<(&str, usize)> = class.into_iter().collect();
    classes.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(b.0)));
    let shown = classes.len().min(TOP_CLASSES);
    let _ = writeln!(out, "classes: {} (top {shown})", classes.len());
    for (k, n) in classes.into_iter().take(TOP_CLASSES) {
        let _ = writeln!(out, "  {k:<12} {n}");
    }
    Ok(out)
}

/// How many classes `loinc stats` lists.
const TOP_CLASSES: usize = 10;

const fn class_type_name(class_type: ClassType) -> &'static str {
    match class_type {
        ClassType::Laboratory => "laboratory",
        ClassType::Clinical => "clinical",
        ClassType::ClaimsAttachments => "claims attachments",
        ClassType::Surveys => "surveys",
    }
}

/// `loinc random codes`.
fn cmd_random_codes(
    count: usize,
    prefix: Option<CodePrefix>,
    seed: u64,
) -> Result<String, CliError> {
    let codes: Vec<String> = match prefix {
        None => loinc_random::loinc_codes(seed, count)?
            .iter()
            .map(ToString::to_string)
            .collect(),
        Some(p) => loinc_random::prefixed_codes(seed, p, count)?
            .iter()
            .map(ToString::to_string)
            .collect(),
    };
    let mut out = codes.join("\n");
    if !out.is_empty() {
        out.push('\n');
    }
    Ok(out)
}

/// `loinc random table`: the CSV itself, or a summary when it went to a file.
fn cmd_random_table(options: &RandomOptions, output: Option<&Path>) -> Result<String, CliError> {
    let csv = generate(options)?.loinc_table_csv();
    let Some(path) = output else {
        return Ok(csv);
    };
    fs::write(path, csv).map_err(|source| CliError::Io {
        path: path.to_path_buf(),
        source,
    })?;
    Ok(format!(
        "wrote {} fictional terms to {} (seed {})\n",
        options.terms,
        path.display(),
        options.seed
    ))
}

/// `loinc random release`: refuses a non-empty directory without `--force`
/// (spec/11 rule 7).
fn cmd_random_release(
    options: &RandomOptions,
    dir: &Path,
    force: bool,
) -> Result<String, CliError> {
    let io_error = |source| CliError::Io {
        path: dir.to_path_buf(),
        source,
    };
    if dir.exists() && !force {
        let mut entries = fs::read_dir(dir).map_err(io_error)?;
        if entries.next().is_some() {
            return Err(CliError::NotEmpty {
                path: dir.to_path_buf(),
            });
        }
    }
    let release = generate(options)?;
    let written = release.write_release(dir).map_err(io_error)?;
    let mut out = format!(
        "wrote a fictional release to {} (seed {}): {} terms, {} Parts, {} answer lists\n",
        dir.display(),
        options.seed,
        release.terms.len(),
        release.parts.len(),
        release.answer_lists.len(),
    );
    for path in written {
        let _ = writeln!(out, "  {}", path.display());
    }
    let _ = writeln!(
        out,
        "try:\n  loinc stats {0}\n  loinc search {0} glucose",
        dir.display()
    );
    Ok(out)
}

// ---------------------------------------------------------------------------
// Output (spec/11 rule 6).

/// How to print terms.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Format {
    /// For people: a block per term (lookup) or one line per term.
    Text,
    /// Tab-separated values with a header row, for scripts and spreadsheets.
    Tsv,
    /// A JSON array of objects.
    Json,
}

/// The TSV columns, in order.
const TSV_COLUMNS: [&str; 11] = [
    "LOINC_NUM",
    "STATUS",
    "CLASS",
    "CLASSTYPE",
    "COMPONENT",
    "PROPERTY",
    "TIME_ASPCT",
    "SYSTEM",
    "SCALE_TYP",
    "METHOD_TYP",
    "LONG_COMMON_NAME",
];

fn render(terms: &[&LoincTerm], format: Format, detailed: bool) -> String {
    match format {
        Format::Text if detailed => terms
            .iter()
            .map(|t| detail(t))
            .collect::<Vec<_>>()
            .join("\n"),
        Format::Text => terms
            .iter()
            .map(|t| {
                format!(
                    "{:<10} {:<11} {}\n",
                    t.code.to_string(),
                    t.status.code(),
                    t.long_common_name
                )
            })
            .collect(),
        Format::Tsv => {
            let mut out = TSV_COLUMNS.join("\t");
            out.push('\n');
            for t in terms {
                let code = t.code.to_string();
                let fields = [
                    code.as_str(),
                    t.status.code(),
                    &t.class,
                    t.class_type.code(),
                    &t.parts.component,
                    &t.parts.property,
                    &t.parts.time,
                    &t.parts.system,
                    t.parts.scale.code(),
                    t.parts.method.as_deref().unwrap_or(""),
                    &t.long_common_name,
                ];
                // A tab or line break inside a value would break the row.
                let fields: Vec<String> = fields
                    .iter()
                    .map(|f| f.replace(['\t', '\n', '\r'], " "))
                    .collect();
                out.push_str(&fields.join("\t"));
                out.push('\n');
            }
            out
        }
        Format::Json => {
            let items: Vec<String> = terms.iter().map(|t| term_json(t)).collect();
            format!("[{}]\n", items.join(","))
        }
    }
}

/// A term as a block of `label: value` lines.
fn detail(t: &LoincTerm) -> String {
    let mut out = String::new();
    let _ = writeln!(out, "{}  {}", t.code, t.long_common_name);
    let mut line = |label: &str, value: &str| {
        if !value.is_empty() {
            let _ = writeln!(out, "  {label:<22} {value}");
        }
    };
    line("fully specified name", &t.fully_specified_name());
    line("status", t.status.code());
    line(
        "class",
        &format!("{} ({})", t.class, class_type_name(t.class_type)),
    );
    for axis in Axis::ALL {
        line(axis.name(), t.parts.get(axis).unwrap_or(""));
    }
    line("short name", t.short_name.as_deref().unwrap_or(""));
    line("display name", t.display_name.as_deref().unwrap_or(""));
    line("consumer name", t.consumer_name.as_deref().unwrap_or(""));
    line(
        "example units",
        t.example_ucum_units.as_deref().unwrap_or(""),
    );
    line("order/observation", t.order_obs.as_deref().unwrap_or(""));
    line("synonyms", &t.related_names.join("; "));
    out
}

fn term_json(t: &LoincTerm) -> String {
    json::object(&[
        ("code", json::string(&t.code.to_string())),
        ("status", json::string(t.status.code())),
        ("class", json::string(&t.class)),
        ("class_type", json::string(t.class_type.code())),
        ("component", json::string(&t.parts.component)),
        ("property", json::string(&t.parts.property)),
        ("time", json::string(&t.parts.time)),
        ("system", json::string(&t.parts.system)),
        ("scale", json::string(t.parts.scale.code())),
        ("method", json::optional(t.parts.method.as_deref())),
        (
            "fully_specified_name",
            json::string(&t.fully_specified_name()),
        ),
        ("long_common_name", json::string(&t.long_common_name)),
        ("short_name", json::optional(t.short_name.as_deref())),
        ("display_name", json::optional(t.display_name.as_deref())),
        ("consumer_name", json::optional(t.consumer_name.as_deref())),
        (
            "example_ucum_units",
            json::optional(t.example_ucum_units.as_deref()),
        ),
        ("order_obs", json::optional(t.order_obs.as_deref())),
        (
            "related_names",
            json::strings(t.related_names.iter().map(String::as_str)),
        ),
    ])
}

#[cfg(test)]
mod tests;
