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
//! | `fake codes [--count N] [--prefix LP]` | fictional codes | no |
//! | `fake table [--terms N] [--output FILE] [--force]` | a fictional `Loinc.csv` | no |
//! | `fake release <DIR> [--terms N]` | a fictional release directory | no |
//!
//! `TABLE` is a `Loinc.csv` file, or a release directory holding
//! `LoincTable/Loinc.csv` (or `Loinc.csv`). `loinc help <SUBCOMMAND>` (or
//! `loinc <SUBCOMMAND> --help`) describes each one's arguments and defaults.
//!
//! Each `fake` run picks a random seed and says which. `--seed` with the same
//! options repeats a run exactly (spec/11 rule 10).
//!
//! # Try it without a LOINC account
//!
//! ```sh
//! loinc fake release ./fake --terms 5000 --seed 42   # fictional; the same every time
//! loinc stats ./fake
//! loinc search ./fake glucose serum
//! loinc filter ./fake --system Urine --scale Ord --format tsv
//! loinc lookup ./fake 9023199-4
//! ```
//!
//! # Design
//!
//! This crate is a thin presentation layer over `loinc-core` and
//! `loinc-fake`: every subcommand is a few lines of formatting around
//! library calls, and new domain logic belongs in those crates.
//!
//! Argument parsing uses [clap](https://docs.rs/clap)'s builder API, the
//! workspace's one external dependency (spec/11 rule 1), with default
//! features off and no derive macros, so it pulls in no proc-macro crates.
//!
//! [`run`] collects output for library callers. [`run_to`] streams query rows.
//! [`run`] returns the output as a `String`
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

mod args;
mod fake;
mod json;
mod render;
use args::{
    command, count, fake_command, fake_options, format, limit, output, prefix, random_seed,
    strings, table, text,
};
use fake::{cmd_fake_codes, cmd_fake_release, cmd_fake_table};
use render::{Format, render};

use clap::ArgMatches;
use clap::error::ErrorKind;
use loinc_core::prelude::*;
use loinc_fake::{FakeError, LOINC_TABLE_PATH};
use std::collections::{BTreeMap, BTreeSet};
use std::error::Error;
use std::fmt::{self, Write as _};
use std::fs::File;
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
    /// Streaming output failed.
    Output(io::Error),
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
    /// `fake release` refused to write into a non-empty directory.
    NotEmpty {
        /// The directory.
        path: PathBuf,
    },
    /// `fake table --output` refused to replace a file.
    FileExists {
        /// The file.
        path: PathBuf,
    },
    /// Fictional data could not be generated (spec/10 rule 3).
    Fake(FakeError),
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
            other => (
                String::new(),
                format!("error: {}\n", escape_control(&other.to_string())),
                code,
            ),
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
            Self::FileExists { path } => {
                write!(f, "{} exists; pass --force to replace it", path.display())
            }
            Self::Fake(e) => e.fmt(f),
            Self::Output(e) => write!(f, "cannot write the output: {e}"),
        }
    }
}

impl Error for CliError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Io { source, .. } => Some(source),
            Self::Table { source, .. } => Some(source),
            Self::Fake(e) => Some(e),
            Self::Output(e) => Some(e),
            _ => None,
        }
    }
}

impl From<FakeError> for CliError {
    fn from(e: FakeError) -> Self {
        Self::Fake(e)
    }
}

/// Run the command line on `args` (without the program name) and return
/// what it prints on success. This omits seed notes. Pass `--seed` to
/// reproduce fake data or use [`run_with_notes`] to capture the chosen seed.
/// `--help` and `--version` succeed with their
/// text, and no arguments at all succeed with the help.
///
/// ```
/// let out = loinc_cli::run(&["check-digit".into(), "8480".into()])?;
/// assert_eq!(out, "8480-6\n");
///
/// let out = loinc_cli::run(&["fake".into(), "codes".into(), "--count".into(), "2".into()])?;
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
    run_with_notes(args, &mut String::new())
}

/// [`run`], also adding to `notes` what the `loinc` binary prints on stderr
/// when a command succeeds: the seed that `fake codes` or `fake table` picked
/// (spec/11 rule 10).
///
/// ```
/// let mut notes = String::new();
/// let args = ["fake".into(), "codes".into()];
/// let codes = loinc_cli::run_with_notes(&args, &mut notes)?;
/// assert_eq!(codes.lines().count(), 10);
/// assert!(notes.starts_with("note: random seed "));
/// # Ok::<(), loinc_cli::CliError>(())
/// ```
///
/// # Errors
///
/// See [`CliError`].
pub fn run_with_notes(args: &[String], notes: &mut String) -> Result<String, CliError> {
    let mut result = String::new();
    dispatch(args, notes, &mut |row| {
        result.push_str(row);
        Ok(())
    })?;
    Ok(result)
}

/// Run a command, streaming search and filter results after table validation.
/// Notes are the same as for [`run_with_notes`]. The caller flushes the writer.
///
/// # Errors
/// Returns [`CliError`] on command failure, including [`CliError::Output`]
/// when writing fails. A partial lookup report stays in [`CliError::Failed`].
pub fn run_to(
    args: &[String],
    notes: &mut String,
    out: &mut impl io::Write,
) -> Result<(), CliError> {
    dispatch(args, notes, &mut |row| out.write_all(row.as_bytes()))
}

fn dispatch(
    args: &[String],
    notes: &mut String,
    emit: &mut dyn FnMut(&str) -> io::Result<()>,
) -> Result<(), CliError> {
    let matches = match command()
        .try_get_matches_from(std::iter::once("loinc").chain(args.iter().map(String::as_str)))
    {
        Ok(matches) => matches,
        Err(e) => {
            return match e.kind() {
                ErrorKind::DisplayHelp | ErrorKind::DisplayVersion => {
                    emit(&e.to_string()).map_err(CliError::Output)
                }
                // `loinc` or `loinc fake` alone asks for nothing wrong
                // (spec/11 rule 3).
                _ if args.is_empty() || matches!(args, [only] if only == "fake") => {
                    emit(&e.to_string()).map_err(CliError::Output)
                }
                _ => Err(CliError::Usage(e.to_string())),
            };
        }
    };
    let message = match matches.subcommand() {
        Some(("code", m)) => cmd_code(&strings(m, "codes")),
        Some(("check-digit", m)) => cmd_check_digit(&strings(m, "items"), prefix(m)),
        Some(("lookup", m)) => cmd_lookup(&table(m), &strings(m, "codes"), format(m)),
        Some(("search", m)) => {
            let store = cmd_search(&table(m), &strings(m, "words"), limit(m))?;
            return render(store.iter(), format(m), false, emit).map_err(CliError::Output);
        }
        Some(("filter", m)) => {
            let store = cmd_filter(&table(m), &Filter::from_matches(m), limit(m))?;
            return render(store.iter(), format(m), false, emit).map_err(CliError::Output);
        }
        Some(("stats", m)) => cmd_stats(&table(m)),
        Some(("fake", m)) => run_fake(m, notes),
        _ => Err(CliError::Usage(command().render_help().to_string())),
    }?;
    emit(&message).map_err(CliError::Output)
}

/// `loinc fake`, with a random seed unless `--seed` gives one (spec/11
/// rule 10).
fn run_fake(m: &ArgMatches, notes: &mut String) -> Result<String, CliError> {
    let Some((name, r)) = m.subcommand() else {
        return Err(CliError::Usage(fake_command().render_help().to_string()));
    };
    let given = r.get_one::<u64>("seed").copied();
    let seed = given.unwrap_or_else(random_seed);
    // Whether the output is only data, so that it cannot say the seed.
    let (out, only_data) = match name {
        "codes" => (cmd_fake_codes(count(r), prefix(r), seed)?, true),
        "table" => {
            let path = output(r);
            let options = fake_options(r, seed);
            let out = cmd_fake_table(&options, path.as_deref(), r.get_flag("force"))?;
            (out, path.is_none())
        }
        _ => {
            let dir = PathBuf::from(text(r, "dir"));
            let options = fake_options(r, seed);
            (
                cmd_fake_release(&options, &dir, r.get_flag("force"))?,
                false,
            )
        }
    };
    if given.is_none() && only_data {
        let _ = writeln!(
            notes,
            "note: random seed {seed}; repeat this run with --seed {seed}"
        );
    }
    Ok(out)
}

/// `loinc code`: one line per code, `CODE<TAB>KIND<TAB>RESULT` (spec/11 rule 5).
fn cmd_code(codes: &[String]) -> Result<String, CliError> {
    let mut report = String::new();
    let mut invalid = 0_usize;
    for code in codes {
        let (kind, result, ok) = check_code(code);
        let _ = writeln!(report, "{}\t{kind}\t{result}", escape_control(code));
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

/// `text` with tabs, line breaks, and other control characters escaped, so
/// that it cannot break a line of output (spec/11 rule 5).
fn escape_control(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        if c.is_control() {
            out.extend(c.escape_default());
        } else {
            out.push(c);
        }
    }
    out
}

/// The kind of a code and whether it is valid, as `(kind, result, ok)`.
fn check_code(code: &str) -> (&'static str, String, bool) {
    let prefix = CodePrefix::ALL
        .into_iter()
        .find(|p| code.starts_with(p.as_str()));
    if code.starts_with(|c: char| c.is_ascii_alphabetic()) {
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
            Err(e) => (
                prefix.map_or("-", prefix_kind),
                format!("invalid: {e}"),
                false,
            ),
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
        Err(e) => {
            // Only a digit shows that a term code was meant (spec/11 rule 5).
            let term = code.starts_with(|c: char| c.is_ascii_digit());
            let kind = if term { "term" } else { "-" };
            (kind, format!("invalid: {e}"), false)
        }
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
        let built = loinc_core::code::check_digit(item).and_then(|digit| match prefix {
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

/// Run a checked table load and attach the resolved path to any error.
fn load(
    path: &Path,
    read: impl FnOnce(BufReader<File>) -> Result<LoincStore, TableError>,
) -> Result<LoincStore, CliError> {
    let path = table_file(path)?;
    let file = File::open(&path).map_err(|source| CliError::Io {
        path: path.clone(),
        source,
    })?;
    read(BufReader::new(file)).map_err(|source| CliError::Table { path, source })
}

/// `loinc lookup`: the terms found, in the order asked for, then an error
/// naming the codes that are not valid and those not in the table (spec/11
/// rules 6 and 9).
fn cmd_lookup(path: &Path, codes: &[String], format: Format) -> Result<String, CliError> {
    let parsed: Vec<Result<LoincCode, CodeError>> = codes
        .iter()
        .map(|text| LoincCode::parse_published(text))
        .collect();
    let wanted: BTreeSet<LoincCode> = parsed.iter().flatten().copied().collect();
    let store = load(path, |reader| {
        LoincStore::from_reader_filtered(reader, |t| wanted.contains(&t.code))
    })?;
    let mut found = Vec::new();
    let mut missing = Vec::new();
    let mut invalid = Vec::new();
    for (text, code) in codes.iter().zip(parsed) {
        match code {
            Ok(code) => match store.get(code) {
                Some(term) => found.push(term),
                None => missing.push(text.as_str()),
            },
            Err(e) => invalid.push(format!("{text:?}: {e}")),
        }
    }
    let mut report = String::new();
    render(found, format, true, &mut |row| {
        report.push_str(row);
        Ok(())
    })
    .map_err(CliError::Output)?;
    let mut problems = Vec::new();
    if !invalid.is_empty() {
        problems.push(format!("not valid: {}", invalid.join("; ")));
    }
    if !missing.is_empty() {
        problems.push(format!("not in the table: {}", missing.join(", ")));
    }
    if problems.is_empty() {
        Ok(report)
    } else {
        Err(CliError::Failed {
            report,
            message: problems.join("; "),
        })
    }
}

/// `loinc search` (spec/06 rule 3).
fn cmd_search(path: &Path, words: &[String], limit: usize) -> Result<LoincStore, CliError> {
    load(path, |reader| {
        LoincStore::from_reader_search(reader, &words.join(" "), limit)
    })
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
fn cmd_filter(path: &Path, filter: &Filter, limit: usize) -> Result<LoincStore, CliError> {
    load(path, |reader| {
        LoincStore::from_reader_filtered_limit(reader, limit, |t| filter.matches(t))
    })
}

/// `loinc stats`: counts, in a fixed order so output is stable.
fn cmd_stats(path: &Path) -> Result<String, CliError> {
    let mut terms = 0_usize;
    let mut status: BTreeMap<Status, usize> = BTreeMap::new();
    let mut class_type: BTreeMap<ClassType, usize> = BTreeMap::new();
    let mut scale: BTreeMap<Scale, usize> = BTreeMap::new();
    let mut class: BTreeMap<String, usize> = BTreeMap::new();
    let mut with_method = 0_usize;
    let bump = |n: &mut usize| *n = n.checked_add(1).unwrap_or(*n);
    // Count each term as it is read, and keep none.
    load(path, |reader| {
        LoincStore::from_reader_filtered(reader, |t| {
            bump(&mut terms);
            bump(status.entry(t.status).or_insert(0));
            bump(class_type.entry(t.class_type).or_insert(0));
            bump(scale.entry(t.parts.scale).or_insert(0));
            match class.get_mut(&t.class) {
                Some(n) => bump(n),
                None => {
                    class.insert(t.class.clone(), 1);
                }
            }
            if t.parts.method.is_some() {
                bump(&mut with_method);
            }
            false
        })
    })?;
    let mut out = String::new();
    let _ = writeln!(out, "terms: {terms}");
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
    let mut classes: Vec<(String, usize)> = class.into_iter().collect();
    classes.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    let shown = classes.len().min(TOP_CLASSES);
    let _ = writeln!(out, "classes: {} (top {shown})", classes.len());
    for (k, n) in classes.into_iter().take(TOP_CLASSES) {
        let _ = writeln!(out, "  {:<12} {n}", escape_control(&k));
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

#[cfg(test)]
mod tests;
