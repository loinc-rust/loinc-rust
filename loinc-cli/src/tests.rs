//! Unit tests for every subcommand, run against a fictional release written
//! to a temporary directory (spec/11).

use super::fake::{posix_quote, powershell_quote, windows_quote, write_table};
use super::render::TSV_COLUMNS;
use super::*;
use loinc_fake::{FakeOptions, generate};
use std::fs;
use std::sync::atomic::{AtomicUsize, Ordering};

static NEXT: AtomicUsize = AtomicUsize::new(0);

/// A fresh, empty directory under the system temp directory.
fn temp_dir(name: &str) -> PathBuf {
    let n = NEXT.fetch_add(1, Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!("loinc-cli-{name}-{}-{n}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    dir
}

fn args(list: &[&str]) -> Vec<String> {
    list.iter().map(|s| (*s).to_owned()).collect()
}

fn ok(list: &[&str]) -> String {
    run(&args(list)).unwrap_or_else(|e| panic!("{list:?}: {e}"))
}

fn err(list: &[&str]) -> CliError {
    run(&args(list)).expect_err("command should fail")
}

/// A release written with the CLI itself, and its path as a string.
fn release(name: &str, terms: &str) -> (PathBuf, String) {
    let dir = temp_dir(name);
    let path = dir.display().to_string();
    ok(&["fake", "release", &path, "--terms", terms, "--seed", "5"]);
    (dir, path)
}

#[test]
fn code_validates_each_kind() {
    let out = ok(&[
        "code",
        "8480-6",
        "LP14082-9",
        "LA6576-8",
        "LL360-9",
        "LG10990-6",
        "11491-6",
    ]);
    let lines: Vec<&str> = out.lines().collect();
    assert_eq!(lines[0], "8480-6\tterm\tvalid");
    assert_eq!(lines[1], "LP14082-9\tpart\tvalid");
    assert_eq!(lines[2], "LA6576-8\tanswer\tvalid");
    assert_eq!(lines[3], "LL360-9\tanswer list\tvalid");
    assert_eq!(lines[4], "LG10990-6\tgroup\tvalid");
    assert!(lines[5].starts_with("11491-6\tterm\tvalid: published exception"));
}

#[test]
fn code_reports_invalid_codes_and_fails() {
    let (stdout, stderr, status) =
        err(&["code", "8480-5", "LP14082-0", "XY1-2", "8480-6"]).into_parts();
    assert_eq!(status, EXIT_FAILURE);
    assert_eq!(stderr, "error: 3 of 4 codes are not valid\n");
    let lines: Vec<&str> = stdout.lines().collect();
    assert_eq!(
        lines[0],
        "8480-5\tterm\tinvalid: LOINC check digit is 5, expected 6"
    );
    assert_eq!(
        lines[1],
        "LP14082-0\tpart\tinvalid: check digit is 0, expected 9"
    );
    assert_eq!(
        lines[2],
        "XY1-2\t-\tinvalid: unknown LOINC code prefix \"XY\""
    );
    assert_eq!(lines[3], "8480-6\tterm\tvalid");
    let one = err(&["code", "x"]);
    assert_eq!(one.to_string(), "1 of 1 code is not valid");
}

#[test]
fn code_prints_one_line_per_input_and_no_kind_it_cannot_read() {
    // spec/11 rule 5.
    let (stdout, _, _) = err(&["code", "--", "84\t80\n-6", "", "?", "-6", "9"]).into_parts();
    let lines: Vec<Vec<&str>> = stdout.lines().map(|l| l.split('\t').collect()).collect();
    assert_eq!(lines.len(), 5);
    assert!(lines.iter().all(|fields| fields.len() == 3));
    let columns = |i: usize| -> Vec<&str> { lines.iter().map(|fields| fields[i]).collect() };
    assert_eq!(columns(0), [r"84\t80\n-6", "", "?", "-6", "9"]);
    assert_eq!(columns(1), ["term", "-", "-", "-", "term"]);
}

#[test]
fn check_digit_for_terms_and_prefixes() {
    assert_eq!(
        ok(&["check-digit", "8480", "2345", "12345"]),
        "8480-6\n2345-7\n12345-5\n"
    );
    assert_eq!(
        ok(&["check-digit", "--prefix", "LP", "14082"]),
        "LP14082-9\n"
    );
    assert_eq!(ok(&["check-digit", "--prefix", "la", "6576"]), "LA6576-8\n");
    let e = err(&["check-digit", "8480", "0123", "x"]);
    let (stdout, stderr, _) = e.into_parts();
    assert_eq!(stdout, "8480-6\n");
    assert!(
        stderr.contains("\"0123\": LOINC item number has a leading zero"),
        "{stderr}"
    );
    assert!(stderr.contains("\"x\": 'x' is not a digit"), "{stderr}");
}

#[test]
fn usage_errors_help_and_version() {
    for bad in [
        &["nope"][..],
        &["code"],
        // The name up to 0.3.2 (spec/11 rule 2).
        &["random", "codes"],
        &["fake", "codes", "--count", "x"],
        &["fake", "release", "d", "--method-percent", "101"],
    ] {
        let e = err(bad);
        assert_eq!(e.exit_code(), EXIT_USAGE, "{bad:?}");
        let message = e.to_string();
        assert!(
            message.contains("Usage:") || message.contains("try '--help'"),
            "{bad:?}: {message}"
        );
    }
    assert!(ok(&["--help"]).contains("Examples:"));
    // spec/11 rule 3: no arguments at all is not a usage error.
    assert!(ok(&[]).contains("Examples:"));
    assert!(ok(&["help", "fake"]).contains("9000000..=9999999"));
    // spec/11 rule 3: nor is `loinc fake` alone; it prints its own help.
    assert!(ok(&["fake"]).contains("Usage: loinc fake"));
    assert!(ok(&["filter", "--help"]).contains("--component <VALUE>"));
    assert_eq!(
        ok(&["--version"]),
        format!("loinc {}\n", env!("CARGO_PKG_VERSION"))
    );
}

#[test]
fn fake_codes_are_deterministic_and_fictional() {
    let a = ok(&["fake", "codes", "--count", "5", "--seed", "3"]);
    assert_eq!(a, ok(&["fake", "codes", "-n", "5", "--seed", "3"]));
    assert_ne!(a, ok(&["fake", "codes", "--count", "5", "--seed", "4"]));
    assert_eq!(a.lines().count(), 5);
    let checked = ok(&["code"].into_iter().chain(a.lines()).collect::<Vec<_>>());
    assert!(checked.lines().all(|l| l.ends_with("\tvalid")));
    let parts = ok(&["fake", "codes", "--count", "3", "--prefix", "LP"]);
    assert!(parts.lines().all(|l| l.starts_with("LP9")));
    assert_eq!(ok(&["fake", "codes", "--count", "0"]), "");
    assert!(matches!(
        err(&["fake", "codes", "--count", "1000001"]),
        CliError::Fake(_)
    ));
}

#[test]
fn fake_table_to_stdout_and_file() {
    let csv = ok(&["fake", "table", "--terms", "7", "--seed", "2"]);
    let store = LoincStore::from_reader(csv.as_bytes()).unwrap();
    assert_eq!(store.len(), 7);
    let dir = temp_dir("table");
    fs::create_dir_all(&dir).unwrap();
    let file = dir.join("Loinc.csv");
    let file_text = file.display().to_string();
    let out = ok(&[
        "fake", "table", "--terms", "7", "--seed", "2", "--output", &file_text,
    ]);
    assert!(out.starts_with("wrote 7 fictional terms to "));
    assert_eq!(fs::read_to_string(&file).unwrap(), csv);
    // spec/11 rule 7: a file is replaced only when told to.
    let again = ["fake", "table", "--terms", "9", "--output", &file_text];
    let e = err(&again);
    assert!(matches!(e, CliError::FileExists { .. }));
    assert!(
        e.to_string()
            .ends_with("Loinc.csv exists; pass --force to replace it")
    );
    assert_eq!(e.exit_code(), EXIT_FAILURE);
    assert_eq!(fs::read_to_string(&file).unwrap(), csv, "left unchanged");
    ok(&[&again[..], &["--force"]].concat());
    assert!(ok(&["stats", &file_text]).starts_with("terms: 9\n"));
    ok(&[
        "fake", "table", "--terms", "7", "--seed", "2", "--output", &file_text, "--force",
    ]);
    // A file path works as TABLE, as does the directory holding Loinc.csv.
    assert!(ok(&["stats", &file_text]).starts_with("terms: 7\n"));
    assert!(ok(&["stats", &dir.display().to_string()]).starts_with("terms: 7\n"));
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn fake_release_refuses_a_non_empty_directory() {
    let (dir, path) = release("refuse", "20");
    let e = err(&["fake", "release", &path]);
    assert!(matches!(e, CliError::NotEmpty { .. }));
    assert!(
        e.to_string()
            .ends_with("is not empty; pass --force to write into it anyway")
    );
    let out = ok(&["fake", "release", &path, "--force", "--terms", "30"]);
    assert!(out.contains(": 30 terms, "), "{out}");
    for relative in loinc_fake::RELEASE_FILES {
        assert!(out.contains(relative), "{relative}");
        assert!(dir.join(relative).is_file());
    }
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn failed_writes_name_the_path() {
    let dir = temp_dir("unwritable");
    fs::create_dir_all(&dir).unwrap();
    let path = dir.display().to_string();
    // A directory cannot be written as a file.
    let e = err(&["fake", "table", "--output", &path]);
    assert!(matches!(e, CliError::Io { .. }) && e.source().is_some());
    assert!(e.to_string().starts_with(&path), "{e}");
    // Nor can a file be used as a directory, with or without --force.
    let file = dir.join("file");
    fs::write(&file, "x").unwrap();
    let file = file.display().to_string();
    for args in [
        &["fake", "release", &file][..],
        &["fake", "release", &file, "--force"],
    ] {
        let e = err(args);
        assert!(matches!(e, CliError::Io { .. }), "{e:?}");
        assert!(e.to_string().starts_with(&file), "{e}");
    }
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn every_error_displays_and_leads_to_its_cause() {
    let usage = err(&["nope"]);
    assert!(usage.source().is_none());
    assert!(!usage.to_string().ends_with('\n'));
    let failed = err(&["code", "x"]);
    assert!(failed.source().is_none());
    let fake = err(&["fake", "codes", "--count", "1000001"]);
    let cause = fake.source().expect("the generator's error");
    assert_eq!(cause.to_string(), fake.to_string());
    let (stdout, stderr, status) = fake.into_parts();
    assert_eq!((stdout.as_str(), status), ("", EXIT_FAILURE));
    assert!(stderr.starts_with("error: ") && stderr.ends_with('\n'));
}

/// The seed in a text such as `(seed 7)` or `random seed 7;`.
fn seed_in(text: &str) -> &str {
    let (_, rest) = text.split_once("seed ").expect("a seed");
    rest.split(|c: char| !c.is_ascii_digit()).next().unwrap()
}

#[test]
fn a_fake_run_without_a_seed_is_random_and_can_be_repeated() {
    // spec/11 rule 10. Output that is only data says its seed in a note.
    for command in [
        &["fake", "codes"][..],
        &["fake", "codes", "--prefix", "LP", "--count", "20"],
        &["fake", "table", "--terms", "20"],
    ] {
        let mut notes = String::new();
        let first = run_with_notes(&args(command), &mut notes).unwrap();
        assert_ne!(first, ok(command), "two runs differ");
        let seed = seed_in(&notes);
        assert!(u32::try_from(seed.parse::<u64>().unwrap()).is_ok());
        assert_eq!(
            notes,
            format!("note: random seed {seed}; repeat this run with --seed {seed}\n")
        );
        let mut again = args(command);
        again.extend(args(&["--seed", seed]));
        let mut no_notes = String::new();
        assert_eq!(run_with_notes(&again, &mut no_notes).unwrap(), first);
        assert_eq!(run(&again).unwrap(), first);
        assert_eq!(no_notes, "", "the seed was given");
    }
}

#[test]
fn a_random_table_file_or_release_says_its_seed() {
    // spec/11 rule 10: in the summary, so there is no note.
    let dir = temp_dir("random-seed");
    let path = dir.display().to_string();
    let release = ["fake", "release", &path, "--terms", "20", "--force"];
    let mut notes = String::new();
    let out = run_with_notes(&args(&release), &mut notes).unwrap();
    let read = || {
        loinc_fake::RELEASE_FILES.map(|relative| fs::read_to_string(dir.join(relative)).unwrap())
    };
    let first = read();
    ok(&release);
    assert_ne!(read(), first, "two runs differ");
    let mut again = args(&release);
    again.extend(args(&["--seed", seed_in(&out)]));
    run(&again).unwrap();
    assert_eq!(read(), first);

    let file = dir.join("table.csv");
    let file_text = file.display().to_string();
    let table = ["fake", "table", "--output", &file_text, "--force"];
    let out = run_with_notes(&args(&table), &mut notes).unwrap();
    let first = fs::read_to_string(&file).unwrap();
    assert_eq!(
        ok(&[
            "fake",
            "table",
            "--seed",
            seed_in(&out.replace(&file_text, ""))
        ]),
        first
    );
    assert_eq!(notes, "");
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn suggested_commands_quote_the_directory() {
    // spec/11 rule 7.
    assert_eq!(posix_quote("./fake-1"), "./fake-1");
    assert_eq!(posix_quote("my fake"), "'my fake'");
    assert_eq!(posix_quote("it's"), r"'it'\''s'");
    assert_eq!(posix_quote("~"), "'~'");
    assert_eq!(posix_quote(""), "''");
    assert_eq!(windows_quote(r"C:\fake-1"), r"C:\fake-1");
    assert_eq!(windows_quote(r"C:\my fake"), r#""C:\my fake""#);
    assert_eq!(windows_quote(r"C:\my fake\"), r#""C:\my fake\\""#);
    assert_eq!(windows_quote("it's"), "\"it's\"");
    assert_eq!(windows_quote(""), "\"\"");
    assert_eq!(
        powershell_quote("$HOME/it's %TEMP%"),
        "'$HOME/it''s %TEMP%'"
    );
    assert_eq!(powershell_quote("test"), "test");
    let dir = temp_dir("with space");
    let path = dir.display().to_string();
    let out = ok(&["fake", "release", &path, "--terms", "3"]);
    // Not shell_quote: a test that calls it cannot notice it is wrong.
    let quoted = if cfg!(windows) {
        format!("\"{path}\"")
    } else {
        format!("'{path}'")
    };
    assert!(out.contains(&format!("  loinc stats {quoted}\n")), "{out}");
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn stats_counts_add_up() {
    let (dir, path) = release("stats", "300");
    let out = ok(&["stats", &path]);
    assert!(out.starts_with("terms: 300\n"));
    let section = |name: &str| -> usize {
        out.split(&format!("{name}:\n"))
            .nth(1)
            .unwrap()
            .lines()
            .take_while(|l| l.starts_with("  "))
            .map(|l| l.rsplit(' ').next().unwrap().parse::<usize>().unwrap())
            .fold(0, usize::wrapping_add)
    };
    assert_eq!(section("status"), 300);
    assert_eq!(section("class type"), 300);
    assert_eq!(section("scale"), 300);
    assert!(out.contains("classes: "));
    assert!(out.contains("\n  1 laboratory "), "{out}");
    assert!(out.contains("\n  2 clinical "), "{out}");
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn lookup_search_and_filter() {
    let (dir, path) = release("query", "300");
    let store = load(&dir, LoincStore::from_reader).unwrap();
    let first = store.iter().next().unwrap();
    let code = first.code.to_string();

    let text = ok(&["lookup", &path, &code]);
    assert!(text.starts_with(&format!("{code}  {}\n", first.long_common_name)));
    assert!(text.contains("  fully specified name"));
    assert!(text.contains("Synthetic"));

    let missing = err(&["lookup", &path, &code, "8480-6"]);
    let (stdout, stderr, status) = missing.into_parts();
    assert_eq!(
        (stdout, stderr, status),
        (
            text,
            "error: not in the table: 8480-6\n".to_owned(),
            EXIT_FAILURE
        )
    );

    // spec/11 rule 9: a malformed code is not just an absent one.
    let (_, stderr, _) = err(&["lookup", &path, "8480-5", "8480-6", "x\ny"]).into_parts();
    assert_eq!(
        stderr,
        "error: not valid: \"8480-5\": LOINC check digit is 5, expected 6; \
         \"x\\ny\": LOINC code has no '-' before its check digit; \
         not in the table: 8480-6\n"
    );
    // spec/11 rule 6: terms come back as asked for, repeats included.
    let second = store.iter().nth(1).unwrap().code.to_string();
    let asked = [&second, &code, &second].map(String::as_str);
    let tsv = ok(&[&["lookup", &path, "--format", "tsv"][..], &asked].concat());
    let got: Vec<&str> = tsv
        .lines()
        .skip(1)
        .filter_map(|l| l.split('\t').next())
        .collect();
    assert_eq!(got, asked);

    let all = ok(&["search", &path, "SYNTHETIC"]);
    assert_eq!(all.lines().count(), 300, "every term is marked");
    assert_eq!(
        ok(&["search", &path, "synthetic", "--limit", "4"])
            .lines()
            .count(),
        4
    );
    assert_eq!(ok(&["search", &path, "no-such-word"]), "");

    let tsv = ok(&["filter", &path, "--system", "bld", "--format", "tsv"]);
    let mut rows = tsv.lines();
    assert_eq!(rows.next(), Some(TSV_COLUMNS.join("\t").as_str()));
    let rows: Vec<&str> = rows.collect();
    assert!(!rows.is_empty());
    assert!(rows.iter().all(|r| r.split('\t').nth(7) == Some("Bld")));
    let expected = store.with_part(Axis::System, "Bld").len();
    assert_eq!(
        rows.len(),
        expected,
        "filter agrees with LoincStore::with_part"
    );

    let none = ok(&["filter", &path, "--method", ""]);
    assert_eq!(
        none.lines().count(),
        store.iter().filter(|t| t.parts.method.is_none()).count()
    );
    let combined = ok(&[
        "filter", &path, "--class", "chem", "--scale", "Qn", "--status", "active",
    ]);
    assert!(combined.lines().all(|l| l.contains(" ACTIVE ")));

    let json = ok(&["filter", &path, "--limit", "2", "--format", "json"]);
    assert!(json.starts_with("[{\"code\":"));
    assert!(json.ends_with("}]\n"));
    assert_eq!(json.matches("\"fully_specified_name\"").count(), 2);
    assert_eq!(ok(&["search", &path, "zzz", "--format", "json"]), "[]\n");
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn table_errors_name_the_path() {
    let dir = temp_dir("errors");
    fs::create_dir_all(&dir).unwrap();
    let path = dir.display().to_string();
    let e = err(&["stats", &path]);
    assert!(matches!(e, CliError::NoTable { .. }));
    assert!(
        e.to_string()
            .ends_with("no LoincTable/Loinc.csv or Loinc.csv in this directory")
    );
    let missing = dir.join("missing.csv").display().to_string();
    let e = err(&["stats", &missing]);
    assert!(matches!(e, CliError::Io { .. }) && e.source().is_some());
    let bad = dir.join("bad.csv");
    fs::write(&bad, "LOINC_NUM\n").unwrap();
    let e = err(&["stats", &bad.display().to_string()]);
    assert!(
        e.to_string().contains("the header has no COMPONENT column"),
        "{e}"
    );
    assert!(e.source().is_some());
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn kinds_survive_malformed_prefixed_items() {
    // spec/11 rule 5.
    let (out, _, code) = err(&["code", "LPbad", "LA", "LL4", "LG5-", "XX1-2"]).into_parts();
    assert_eq!(code, EXIT_FAILURE);
    let kinds: Vec<_> = out.lines().map(|l| l.split('\t').nth(1).unwrap()).collect();
    assert_eq!(kinds, ["part", "answer", "answer list", "group", "-"]);
}

#[test]
fn paths_cannot_split_a_runtime_error() {
    // spec/11 rule 4.
    let path = temp_dir("missing").join("a\nb\tc");
    let (_, stderr, status) = err(&["stats", &path.to_string_lossy()]).into_parts();
    assert_eq!(status, EXIT_FAILURE);
    assert_eq!(stderr.lines().count(), 1);
    assert!(stderr.contains(r"a\nb\tc"));
}

#[test]
fn no_force_protects_a_table_created_during_generation() {
    // spec/11 rule 7. Interleave two writers without relying on timing.
    let dir = temp_dir("race");
    fs::create_dir(&dir).unwrap();
    let path = dir.join("table.csv");
    let data = ok(&["fake", "table", "--terms", "1"]);
    fs::write(&path, "other writer").unwrap();
    assert_eq!(
        write_table(&path, data.as_bytes(), false)
            .unwrap_err()
            .exit_code(),
        EXIT_FAILURE
    );
    assert_eq!(fs::read_to_string(path).unwrap(), "other writer");
    #[cfg(unix)]
    write_table(Path::new("/dev/null"), data.as_bytes(), false).unwrap();
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn blocked_accessories_leave_the_previous_table_in_place() {
    // spec/10 rule 11, spec/11 rule 7.
    let dir = temp_dir("blocked");
    fs::create_dir_all(dir.join("LoincTable")).unwrap();
    let table = dir.join(LOINC_TABLE_PATH);
    fs::write(&table, "original").unwrap();
    fs::write(dir.join("AccessoryFiles"), "unrelated").unwrap();
    let e = err(&[
        "fake",
        "release",
        &dir.to_string_lossy(),
        "--force",
        "--terms",
        "1",
    ]);
    assert!(e.to_string().contains("AccessoryFiles"), "{e}");
    assert_eq!(fs::read_to_string(table).unwrap(), "original");
    assert_eq!(
        fs::read_to_string(dir.join("AccessoryFiles")).unwrap(),
        "unrelated"
    );
    assert!(!dir.join(".loinc-staging").exists());
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn limited_commands_return_the_lowest_codes_and_check_late_rows() {
    // spec/11 rule 6, spec/06 rule 7. Reverse the generated rows.
    let (dir, path) = release("limit", "6");
    let table = dir.join(LOINC_TABLE_PATH);
    let csv = fs::read_to_string(&table).unwrap();
    let mut lines = csv.lines();
    let header = lines.next().unwrap();
    let mut rows: Vec<_> = lines.collect();
    rows.reverse();
    let input = format!("{header}\n{}\n", rows.join("\n"));
    for command in [&["search", &path, "synthetic"][..], &["filter", &path][..]] {
        fs::write(&table, &input).unwrap();
        let limited = [command, &["--limit", "2"]].concat();
        let all = ok(command);
        assert_eq!(
            ok(&limited),
            all.lines()
                .take(2)
                .map(|l| format!("{l}\n"))
                .collect::<String>()
        );
        for extra in [rows[0], "bad"] {
            fs::write(&table, format!("{input}{extra}\n")).unwrap();
            assert!(matches!(err(&limited), CliError::Table { .. }));
        }
    }
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn claims_attachments_are_named_in_both_reports() {
    // spec/04 rule 4. Keep the fixture fictional.
    let dir = temp_dir("claims");
    fs::create_dir(&dir).unwrap();
    let mut data = generate(&FakeOptions::new().with_terms(1)).unwrap();
    data.terms[0].class_type = ClassType::ClaimsAttachments;
    let path = dir.to_string_lossy();
    data.write_new_release(&dir).unwrap();
    assert!(ok(&["stats", &path]).contains("3 claims attachments"));
    assert!(
        ok(&["lookup", &path, &data.terms[0].code.to_string()]).contains("(claims attachments)")
    );
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn streamed_results_match_library_and_propagate_io_failures() {
    // spec/11 rules 4, 6 and 8.
    let (dir, path) = release("stream", "100");
    for format in ["json", "text", "tsv"] {
        let argv = args(&["filter", &path, "--format", format]);
        let mut bytes = Vec::new();
        run_to(&argv, &mut String::new(), &mut bytes).unwrap();
        assert_eq!(bytes, run(&argv).unwrap().as_bytes());
        let mut small = [0; 16];
        let failure = run_to(&argv, &mut String::new(), &mut small.as_mut_slice()).unwrap_err();
        assert!(failure.to_string().contains("cannot write the output"));
        assert!(failure.source().is_some());
        assert_ne!(small, [0; 16]);
    }
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn windows_suggestions_distinguish_variable_expansion() {
    // spec/11 rule 7. Exercise each shell even on non-Windows hosts.
    let mut output = String::new();
    fake::suggestions(&mut output, "-plain", true);
    assert!(output.contains("try:\n  loinc stats -- -plain\n"));
    output.clear();
    fake::suggestions(&mut output, "$HOME's data", true);
    assert!(output.contains("PowerShell:\n  loinc stats '$HOME''s data'\n"));
    assert!(output.contains("cmd.exe:\n  loinc stats \"$HOME's data\"\n"));
    for path in ["%TEMP%", "!value!"] {
        output.clear();
        fake::suggestions(&mut output, path, true);
        assert!(output.contains(&format!("PowerShell:\n  loinc stats '{path}'\n")));
        assert!(!output.contains("cmd.exe"));
    }
}

#[test]
fn table_values_cannot_control_the_terminal() {
    // spec/11 rule 6.
    let dir = temp_dir("controls");
    fs::create_dir_all(&dir).unwrap();
    let path = dir.join("Loinc.csv");
    fs::write(
        &path,
        "LOINC_NUM,COMPONENT,PROPERTY,TIME_ASPCT,SYSTEM,SCALE_TYP,METHOD_TYP,CLASS,CLASSTYPE,STATUS,LONG_COMMON_NAME\n\
         8480-6,\"Com\u{1b}[31m\",Pres,Pt,Arterial,Qn,,\"BP\u{7}\",2,ACTIVE,\"Two\nlines\there\u{1b}[2J\"\n",
    )
    .unwrap();
    let path = path.display().to_string();
    for command in [
        vec!["lookup", path.as_str(), "8480-6"],
        vec!["lookup", path.as_str(), "8480-6", "--format", "tsv"],
        vec!["filter", path.as_str()],
        vec!["stats", path.as_str()],
    ] {
        let out = ok(&command);
        assert!(
            out.chars()
                .all(|c| !c.is_control() || c == '\n' || c == '\t'),
            "{command:?}: {out:?}"
        );
    }
    assert_eq!(ok(&["filter", &path]).lines().count(), 1);
    let tsv = ok(&["filter", &path, "--format", "tsv"]);
    assert!(tsv.ends_with("\tTwo lines here\\u{1b}[2J\n"), "{tsv:?}");
    fs::remove_dir_all(&dir).unwrap();
}
