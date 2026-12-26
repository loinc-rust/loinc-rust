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
fn a_random_seed_is_a_note_on_stderr() {
    // spec/11 rules 4 and 10: stdout stays only the codes.
    let out = loinc(&["fake", "codes", "--count", "3"]);
    assert_eq!(out.status.code(), Some(0));
    assert_eq!(text(&out.stdout).lines().count(), 3);
    let note = text(&out.stderr);
    let seed = note
        .strip_prefix("note: random seed ")
        .and_then(|rest| rest.split(';').next())
        .expect("the seed");
    let again = loinc(&["fake", "codes", "--count", "3", "--seed", seed]);
    assert_eq!(again.stdout, out.stdout);
    assert!(again.stderr.is_empty());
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
    // spec/11 rule 3: a command without the arguments it needs.
    assert_eq!(loinc(&["fake"]).status.code(), Some(2));
}

#[test]
fn no_arguments_print_the_help() {
    // spec/11 rule 3. winget's installation check runs the program this way.
    let out = loinc(&[]);
    assert_eq!(out.status.code(), Some(0));
    assert!(text(&out.stdout).contains("Usage: loinc"));
    assert!(out.stderr.is_empty());
}

#[cfg(unix)]
#[test]
fn an_argument_that_is_not_utf8_is_a_usage_error() {
    use std::os::unix::ffi::OsStrExt;
    let out = Command::new(env!("CARGO_BIN_EXE_loinc"))
        .arg("code")
        .arg(std::ffi::OsStr::from_bytes(b"8480-\xff"))
        .output()
        .expect("the loinc binary runs");
    assert_eq!(out.status.code(), Some(2));
    assert!(out.stdout.is_empty());
    assert_eq!(text(&out.stderr), "error: argument 2 is not valid UTF-8\n");
}

#[cfg(target_os = "linux")]
#[test]
fn a_failed_write_exits_one() {
    // spec/11 rule 4: every write to /dev/full fails as a full disk does.
    let full = std::fs::OpenOptions::new()
        .write(true)
        .open("/dev/full")
        .expect("/dev/full");
    let out = Command::new(env!("CARGO_BIN_EXE_loinc"))
        .args(["check-digit", "8480"])
        .stdout(full)
        .output()
        .expect("the loinc binary runs");
    assert_eq!(out.status.code(), Some(1));
    assert!(text(&out.stderr).starts_with("error: cannot write the output: "));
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
fn the_license_texts_are_in_the_crate() {
    // spec/12 rule 5.
    for file in ["LICENSE-MIT", "LICENSE-APACHE"] {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(file);
        assert!(path.is_file(), "{file}");
    }
}

/// A file elsewhere in the repository; absent from the published crate.
fn repository_file(path: &str) -> Option<String> {
    std::fs::read_to_string(format!("{}/../{path}", env!("CARGO_MANIFEST_DIR"))).ok()
}

/// Whether a job of `release.yml` lists `target` among its `targets`.
fn builds(workflow: &str, target: &str) -> bool {
    workflow
        .lines()
        .filter_map(|line| line.split_once("targets: "))
        .flat_map(|(_, targets)| targets.split([' ', '}']))
        .any(|listed| listed == target)
}

#[test]
fn homebrew_formula_installs_pinned_builds_of_the_release_targets() {
    // spec/homebrew rules 1-2.
    let (Some(formula), Some(workflow)) = (
        repository_file("homebrew-tap/Formula/loinc.rb"),
        repository_file(".github/workflows/release.yml"),
    ) else {
        return;
    };
    for target in [
        "aarch64-apple-darwin",
        "x86_64-apple-darwin",
        "aarch64-unknown-linux-musl",
        "x86_64-unknown-linux-musl",
    ] {
        assert!(formula.contains(&format!("-{target}.tar.gz\"")), "{target}");
        assert!(builds(&workflow, target), "{target}");
    }
    // Rule 2: a wrong tag stops the release before anything is built.
    assert!(workflow.contains("needs: version"));
    assert!(workflow.contains(r#"if [ "$TAG" != "v$version" ]"#));
    let digests: Vec<&str> = formula
        .lines()
        .filter_map(|line| line.trim().strip_prefix("sha256 \""))
        .filter_map(|rest| rest.strip_suffix('"'))
        .collect();
    assert_eq!(digests.len(), 4);
    // Rule 6: a bottle for each platform, from the release for this version.
    let version = formula
        .lines()
        .find_map(|line| line.trim().strip_prefix("version \"")?.strip_suffix('"'))
        .expect("a version");
    let tap = "https://github.com/loinc-rust/homebrew-tap/releases/download";
    assert!(formula.contains(&format!("root_url \"{tap}/loinc-{version}\"")));
    for tag in ["arm64_big_sur", "big_sur", "arm64_linux", "x86_64_linux"] {
        let line = format!("sha256 cellar: :any_skip_relocation, {tag}:");
        assert_eq!(formula.matches(&line).count(), 1, "{tag}");
    }
    assert!(
        digests
            .iter()
            .all(|d| d.len() == 64 && d.bytes().all(|b| b.is_ascii_hexdigit()))
    );
    assert!(!formula.contains("depends_on"), "{formula}");
}

#[test]
fn install_directions_agree_everywhere() {
    // spec/homebrew and spec/winget: every page gives the same commands, and
    // until winget has the package, every page says so.
    let pages = [
        "README.md",
        "loinc-cli/README.md",
        "loinc-rust/README.md",
        "skills/loinc-rust-skill/SKILL.md",
        "loinc-rust.github.io/src/lib/content.ts",
        "loinc-rust.github.io/static/llms.txt",
        "loinc-rust.github.io/static/llms.json",
    ];
    let texts: Vec<String> = pages.iter().filter_map(|p| repository_file(p)).collect();
    if texts.len() < pages.len() {
        return;
    }
    let pending = |text: &str| text.to_lowercase().contains("not yet available");
    for (page, text) in pages.iter().zip(&texts) {
        for command in [
            "brew install loinc-rust/tap/loinc",
            "winget install loinc",
            "cargo install loinc-cli",
        ] {
            assert!(text.contains(command), "{page}: {command}");
        }
        assert_eq!(pending(text), pending(&texts[0]), "{page}");
        if page.ends_with("llms.json") {
            assert_eq!(pending(text), text.contains("\"available\": false"));
        }
    }
}

#[test]
fn the_release_builds_the_archives_the_winget_manifest_pins() {
    // spec/winget rules 1-2.
    let (Some(script), Some(workflow)) = (
        repository_file("bin/make-winget-manifest"),
        repository_file(".github/workflows/release.yml"),
    ) else {
        return;
    };
    for target in ["aarch64-pc-windows-msvc", "x86_64-pc-windows-msvc"] {
        assert!(script.contains(&format!("-{target}.zip")), "{target}");
        assert!(builds(&workflow, target), "{target}");
    }
    assert!(workflow.contains("target-feature=+crt-static"));
    assert!(workflow.contains("sha256sum *.tar.gz *.zip > SHA256SUMS"));
}

#[test]
fn suggested_commands_accept_a_leading_hyphen() {
    // spec/11 rule 7. Give the child a private working directory.
    let dir = std::env::temp_dir().join(format!("loinc-hyphen-{}", std::process::id()));
    std::fs::create_dir(&dir).expect("empty directory");
    let run = |args: &[&str]| {
        let out = Command::new(env!("CARGO_BIN_EXE_loinc"))
            .current_dir(&dir)
            .args(args)
            .output()
            .expect("loinc");
        assert!(out.status.success(), "{args:?} {}", text(&out.stderr));
        text(&out.stdout)
    };
    let out = run(&["fake", "release", "--terms", "1", "--", "-demo"]);
    let suggestions: Vec<_> = out
        .lines()
        .filter_map(|l| l.strip_prefix("  loinc "))
        .collect();
    assert_eq!(suggestions, ["stats -- -demo", "search -- -demo glucose"]);
    for line in suggestions {
        run(&line.split_whitespace().collect::<Vec<_>>());
    }
    std::fs::remove_dir_all(dir).expect("cleanup");
}

#[test]
fn containerfile_and_scripts_follow_the_podman_spec() {
    // spec/containerization-with-podman rules 1-8.
    let (Some(cf), Some(ci), Some(wf), Some(exc)) = (
        repository_file("Containerfile"),
        repository_file(".containerignore"),
        repository_file(".github/workflows/container.yml"),
        repository_file("spec/containerization-with-podman/exceptions.json"),
    ) else {
        return;
    };

    assert!(cf.contains("ARG BASE_IMAGE=registry.fedoraproject.org/fedora@sha256:"));
    assert!(cf.contains("FROM scratch"));
    assert!(cf.contains("USER 65532:65532"));
    assert!(cf.contains("ENTRYPOINT [\"/usr/bin/loinc\"]"));
    assert!(cf.contains("PT_INTERP"));
    assert!(cf.contains("llvm-readobj"));
    assert!(!cf.contains("docker.io"));
    assert!(!cf.contains("gcr.io"));
    assert!(!cf.contains("pkg.dev"));

    let first_ignore = ci
        .lines()
        .map(str::trim)
        .find(|line| !line.is_empty() && !line.starts_with('#'));
    assert_eq!(first_ignore, Some("*"));

    assert!(wf.contains("ubuntu-latest"));
    assert!(wf.contains("ubuntu-24.04-arm"));
    assert!(wf.contains("bin/test-container"));
    assert!(wf.contains("bin/update-container-pins --check"));
    assert!(!wf.contains("uses: docker/"));
    assert!(!wf.contains("uses: google-github-actions/"));

    assert!(exc.contains("\"exceptions\""));
}
