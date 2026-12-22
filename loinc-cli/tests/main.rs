//! End-to-end tests of the `loinc` binary: exit statuses and which
//! stream each part of the output goes to (spec/11 rules 3-4), plus the
//! dependency rule (CLAUDE.md rule 2, spec/11 rule 1).

#![forbid(unsafe_code)]
#![expect(
    clippy::expect_used,
    reason = "test helpers may panic on a broken environment"
)]

use std::process::{Command, Output};

fn loinc(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_loinc"))
        .args(args)
        .output()
        .expect("the loinc binary runs")
}

fn text(bytes: &[u8]) -> String {
    String::from_utf8(bytes.to_vec()).expect("UTF-8 output")
}

#[test]
fn success_prints_to_stdout_and_exits_zero() {
    let out = loinc(&["check-digit", "8480"]);
    assert_eq!(out.status.code(), Some(0));
    assert_eq!(text(&out.stdout), "8480-6\n");
    assert!(out.stderr.is_empty());
}

#[test]
fn failure_keeps_the_report_on_stdout_and_exits_one() {
    let out = loinc(&["code", "8480-6", "8480-5"]);
    assert_eq!(out.status.code(), Some(1));
    assert!(text(&out.stdout).starts_with("8480-6\tterm\tvalid\n8480-5\tterm\tinvalid"));
    assert_eq!(text(&out.stderr), "error: 1 of 2 codes is not valid\n");
}

#[test]
fn usage_errors_exit_two() {
    let out = loinc(&["no-such-subcommand"]);
    assert_eq!(out.status.code(), Some(2));
    assert!(out.stdout.is_empty());
    assert!(text(&out.stderr).contains("Usage:"));
    let bare = loinc(&[]);
    assert_eq!(bare.status.code(), Some(2));
}

#[test]
fn help_exits_zero() {
    let out = loinc(&["--help"]);
    assert_eq!(out.status.code(), Some(0));
    assert!(text(&out.stdout).contains("fake"));
}

#[test]
fn dependencies_are_clap_and_workspace_crates_only() {
    // CLAUDE.md rule 2 and spec/11 rule 1: clap is the workspace's one
    // external dependency, and only this crate may use it.
    let manifest = include_str!("../Cargo.toml");
    let dependencies: Vec<&str> = manifest
        .split("[dependencies]")
        .nth(1)
        .expect("a [dependencies] table")
        .lines()
        .map(str::trim)
        .take_while(|l| !l.starts_with('['))
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .filter_map(|l| l.split([' ', '=', '.']).next())
        .collect();
    assert_eq!(dependencies, ["clap", "loinc-fake", "loinc-core"]);
    let clap = manifest
        .lines()
        .find(|l| l.starts_with("clap "))
        .expect("clap line");
    assert!(clap.contains("default-features = false"), "{clap}");
    assert!(
        clap.contains(r#"features = ["std", "help", "usage", "error-context"]"#),
        "{clap}"
    );
}

#[test]
fn homebrew_formula_builds_this_crate_from_a_pinned_tag() {
    // spec/homebrew rule 1. The formula is outside the published crate.
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../homebrew-tap/Formula/loinc.rb"
    );
    let Ok(formula) = std::fs::read_to_string(path) else {
        return;
    };
    assert!(formula.contains("/archive/refs/tags/v"), "{formula}");
    assert!(formula.contains("std_cargo_args(path: \"loinc-cli\")"));
    let digest = formula
        .lines()
        .find_map(|line| line.trim().strip_prefix("sha256 \""))
        .and_then(|rest| rest.strip_suffix('"'))
        .unwrap();
    assert_eq!(digest.len(), 64);
    assert!(digest.bytes().all(|b| b.is_ascii_hexdigit()));
}
