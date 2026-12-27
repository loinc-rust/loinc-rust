//! Fake data, file creation and command suggestions (spec/11 rules 7 and 10).
use super::CliError;
use loinc_core::prelude::CodePrefix;
use loinc_fake::{FakeOptions, generate};
use std::fmt::Write as _;
use std::fs::{self, File};
use std::io::{self, Write as _};
use std::path::Path;

/// `loinc fake codes`.
pub(super) fn cmd_fake_codes(
    count: usize,
    prefix: Option<CodePrefix>,
    seed: u64,
) -> Result<String, CliError> {
    let codes: Vec<String> = match prefix {
        None => loinc_fake::loinc_codes(seed, count)?
            .iter()
            .map(ToString::to_string)
            .collect(),
        Some(p) => loinc_fake::prefixed_codes(seed, p, count)?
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

/// `loinc fake table`: the CSV itself, or a summary when it went to a file.
/// It refuses to replace a file without `--force` (spec/11 rule 7).
pub(super) fn cmd_fake_table(
    options: &FakeOptions,
    output: Option<&Path>,
    force: bool,
) -> Result<String, CliError> {
    let csv = generate(options)?.loinc_table_csv();
    let Some(path) = output else {
        return Ok(csv);
    };
    write_table(path, csv.as_bytes(), force)?;
    Ok(format!(
        "wrote {} fictional terms to {} (seed {})\n",
        options.terms,
        path.display(),
        options.seed
    ))
}

// The open itself must decide whether the file exists (spec/11 rule 7).
pub(super) fn write_table(path: &Path, data: &[u8], force: bool) -> Result<(), CliError> {
    let io_error = |source| CliError::Io {
        path: path.to_owned(),
        source,
    };
    if force {
        return fs::write(path, data).map_err(io_error);
    }
    let mut file = match File::create_new(path) {
        Ok(file) => file,
        Err(e) if e.kind() == io::ErrorKind::AlreadyExists && !path.is_dir() => {
            let exists = || CliError::FileExists {
                path: path.to_owned(),
            };
            if path.is_file() {
                return Err(exists());
            }
            // Allow a pipe or device such as /dev/stdout. Open without
            // truncation and check the handle in case the path changed.
            let file = File::options().write(true).open(path).map_err(io_error)?;
            if file.metadata().map_err(io_error)?.is_file() {
                return Err(exists());
            }
            file
        }
        Err(e) => return Err(io_error(e)),
    };
    file.write_all(data).map_err(io_error)
}

/// `loinc fake release`: refuses a non-empty directory without `--force`
/// (spec/11 rule 7).
pub(super) fn cmd_fake_release(
    options: &FakeOptions,
    dir: &Path,
    force: bool,
) -> Result<String, CliError> {
    let release = generate(options)?;
    let written = if force {
        release.write_release(dir)
    } else {
        release.write_new_release(dir)
    }
    .map_err(|source| match source.kind() {
        io::ErrorKind::DirectoryNotEmpty if !force => CliError::NotEmpty {
            path: dir.to_owned(),
        },
        _ => CliError::Io {
            path: dir.to_owned(),
            source,
        },
    })?;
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
    suggestions(&mut out, &dir.to_string_lossy(), cfg!(windows));
    Ok(out)
}

pub(super) fn suggestions(out: &mut String, text: &str, windows: bool) {
    let separator = if text.starts_with('-') { "-- " } else { "" };
    let mut suggest = |label: &str, path: &str| {
        let _ = writeln!(
            out,
            "{label}:\n  loinc stats {separator}{path}\n  loinc search {separator}{path} glucose"
        );
    };
    if windows {
        let ps = powershell_quote(text);
        let cmd = windows_quote(text);
        if ps == cmd {
            suggest("try", &ps);
        } else {
            suggest("PowerShell", &ps);
            if !text.contains(['%', '!']) {
                suggest("cmd.exe", &cmd);
            }
        }
    } else {
        suggest("try", &posix_quote(text));
    }
}

/// Quote a literal PowerShell argument, including variable and escape markers.
pub(super) fn powershell_quote(text: &str) -> String {
    if windows_plain(text) {
        text.to_owned()
    } else {
        format!("'{}'", text.replace('\'', "''"))
    }
}

fn windows_plain(text: &str) -> bool {
    !text.is_empty()
        && text
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || r"\/._-+:".contains(c))
}

/// `text` as one POSIX shell word.
pub(super) fn posix_quote(text: &str) -> String {
    let plain = |c: char| c.is_ascii_alphanumeric() || "/._-+,:@%=".contains(c);
    if !text.is_empty() && text.chars().all(plain) {
        text.to_owned()
    } else {
        format!("'{}'", text.replace('\'', r"'\''"))
    }
}

/// `text`, a Windows path, as one word for `cmd.exe`. A path
/// cannot contain a double quote.
pub(super) fn windows_quote(text: &str) -> String {
    if windows_plain(text) {
        return text.to_owned();
    }
    // A backslash before the closing quote would escape it.
    let end = "\\".repeat(text.chars().rev().take_while(|c| *c == '\\').count());
    format!("\"{text}{end}\"")
}
