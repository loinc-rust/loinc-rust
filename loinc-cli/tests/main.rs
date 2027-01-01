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
    assert_eq!(loinc(&["code"]).status.code(), Some(2));
}

#[test]
fn no_arguments_print_the_help() {
    // spec/11 rule 3. winget's installation check runs the program this way.
    let out = loinc(&[]);
    assert_eq!(out.status.code(), Some(0));
    assert!(text(&out.stdout).contains("Usage: loinc"));
    assert!(out.stderr.is_empty());

    let out = loinc(&["fake"]);
    assert_eq!(out.status.code(), Some(0));
    assert!(text(&out.stdout).contains("Usage: loinc fake"));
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
    let manifest = if std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("Cargo.toml.orig")
        .is_file()
    {
        std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/Cargo.toml.orig"))
            .expect("packaged source manifest")
    } else {
        include_str!("../Cargo.toml").to_owned()
    };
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
    assert!(!manifest.contains("dev-dependencies]"));
    assert!(!manifest.contains("build-dependencies]"));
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
fn release_overflow_checks_survive_packaging() {
    // spec/12 rule 6. In a packaged crate this reads Cargo's normalized manifest.
    for manifest in [
        Some(include_str!("../Cargo.toml").to_owned()),
        repository_file("Cargo.toml"),
    ]
    .into_iter()
    .flatten()
    {
        let mut lines = manifest.lines().map(str::trim);
        assert!(lines.any(|line| line == "[profile.release]"));
        assert!(
            lines
                .take_while(|line| !line.starts_with('['))
                .any(|line| line == "overflow-checks = true")
        );
    }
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
    repository_input(std::path::Path::new(env!("CARGO_MANIFEST_DIR")), path)
}

fn repository_input(manifest: &std::path::Path, path: &str) -> Option<String> {
    // Cargo packages contain Cargo.toml.orig. Never silently skip files in
    // the workspace when an input is unreadable (spec/tests/optimizations rule 2).
    if manifest.join("Cargo.toml.orig").is_file() && !manifest.join("../Cargo.toml").is_file() {
        return None;
    }
    Some(std::fs::read_to_string(manifest.join("..").join(path)).expect(path))
}

/// A workflow without its comments, which run nothing.
fn live(workflow: &str) -> String {
    workflow
        .lines()
        .filter(|line| !line.trim_start().starts_with('#'))
        .map(|line| line.split_once(" #").map_or(line, |(code, _)| code))
        .collect::<Vec<_>>()
        .join("\n")
}

/// A workflow file, without its comments.
fn workflow_file(name: &str) -> Option<String> {
    repository_file(&format!(".github/workflows/{name}")).map(|text| live(&text))
}

/// The shell lines of each `run:` value in a workflow.
fn run_lines(workflow: &str) -> Vec<String> {
    let mut lines = Vec::new();
    let mut block = None;
    for line in live(workflow).lines() {
        let text = line.trim_start();
        let indent = line.len().saturating_sub(text.len());
        if let Some(depth) = block {
            if text.is_empty() || indent > depth {
                lines.push(text.to_owned());
                continue;
            }
            block = None;
        }
        let (text, dash) = text
            .strip_prefix("- ")
            .map_or((text, 0), |rest| (rest, 2_usize));
        if let Some(value) = text.strip_prefix("run:") {
            let value = value.trim();
            if value.starts_with(['|', '>']) {
                block = Some(indent.saturating_add(dash));
            } else {
                lines.push(value.to_owned());
            }
        }
    }
    lines
}

/// Whether a step runs `command`, rather than merely mentioning it. A
/// workflow that switches anything off for good can be relied on for nothing.
fn runs(workflow: &str, command: &str) -> bool {
    let switched_off = live(workflow).lines().any(|line| {
        let line = line.trim_start();
        let line = line.strip_prefix("- ").unwrap_or(line);
        matches!(line.trim_end(), "if: false" | "if: ${{ false }}")
    });
    !switched_off
        && run_lines(workflow).iter().any(|line| {
            line.split(['(', ';', '|', '&']).any(|part| {
                let mut part = part.trim_start();
                loop {
                    let found = part
                        .strip_prefix(command)
                        .is_some_and(|rest| rest.is_empty() || rest.starts_with([' ', ')']));
                    if found {
                        return true;
                    }
                    // Skip a leading `NAME=value`.
                    match part.split_once(' ') {
                        Some((word, rest)) if word.contains('=') => part = rest.trim_start(),
                        _ => return false,
                    }
                }
            })
        })
}

#[test]
fn a_mention_of_a_command_does_not_run_it() {
    // spec/tests/optimizations rule 10.
    for disabled in [
        "      - run: \"true\" # bin/test-container\n",
        "      # - run: bin/test-container\n",
        "      - run: |\n          true # bin/test-container\n",
        "      - run: echo bin/test-container\n",
        "      - name: bin/test-container\n",
        "      - if: false\n        run: bin/test-container\n",
        "      - run: bin/test-container\n        if: ${{ false }}\n",
        "      - run: bin/test-container-runtime\n",
        "      - run: |\n          true\n        env:\n          X: bin/test-container\n",
    ] {
        assert!(!runs(disabled, "bin/test-container"), "{disabled}");
    }
    for enabled in [
        "      - run: bin/test-container\n",
        "        run: |\n          cd x\n\n          DIR=1 bin/test-container host\n",
        "      - run: |\n          dir=$(bin/test-container)\n",
        "      - run: cd x && bin/test-container\n",
    ] {
        assert!(runs(enabled, "bin/test-container"), "{enabled}");
    }
}

/// The step that checks an installed executable's machine type.
fn architecture_check(path: &str) -> String {
    format!(
        "./.github/scripts/check-windows-architecture.ps1 -Path {path} -Architecture $env:RUNNER_ARCH"
    )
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
        workflow_file("release.yml"),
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
    assert!(workflow.contains("default: false"));
    assert!(workflow.contains("needs.version.outputs.commit == github.sha"));
    assert!(workflow.contains("ref: ${{ needs.version.outputs.commit }}"));
    let brew = workflow_file("homebrew.yml").expect("workspace workflow");
    assert!(runs(&brew, "shasum -a 256 -c -"));
    assert!(!brew.contains("install/HEAD"));
    let mac = workflow_file("macos.yml").expect("workspace workflow");
    assert!(mac.contains("  pull_request:"));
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

/// Whether a line of `page` says that `manager` is not yet available.
fn marked_pending(page: &str, manager: &str) -> bool {
    page.lines().any(|line| {
        let line = line.to_lowercase();
        line.contains("not yet available") && line.contains(manager)
    })
}

/// What `llms.json` records for a package manager.
fn available(json: &str, manager: &str) -> bool {
    let entry = json
        .split_once(&format!("\"manager\": \"{manager}\""))
        .and_then(|(_, rest)| rest.split('}').next())
        .expect(manager);
    let available = entry.contains("\"available\": true");
    assert_ne!(
        available,
        entry.contains("\"available\": false"),
        "{manager}"
    );
    assert_ne!(
        available,
        entry.contains("Not yet available"),
        "{manager}: note"
    );
    available
}

#[test]
fn one_managers_notice_does_not_stand_for_anothers() {
    let page = "winget install loinc  # not yet available\nchoco install loinc  # Windows\n";
    assert!(marked_pending(page, "winget"));
    assert!(!marked_pending(page, "choco"));
}

#[test]
fn install_directions_agree_everywhere() {
    // spec/homebrew, spec/winget rule 6 and spec/chocolatey rule 6: every page
    // gives the same commands, and says that a package is not yet available
    // exactly when llms.json does.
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
    let json = texts.last().expect("llms.json");
    let managers = [("winget", "winget"), ("choco", "Chocolatey")];
    for (page, text) in pages.iter().zip(&texts) {
        for command in [
            "brew install loinc-rust/tap/loinc",
            "sudo apt install loinc",
            "loinc-cli-installer.sh",
            "loinc-cli-installer.ps1",
            "winget install loinc",
            "choco install loinc",
            "scoop install loinc-rust/loinc",
            "cargo install loinc-cli",
        ] {
            assert!(text.contains(command), "{page}: {command}");
        }
        if page.ends_with("llms.json") {
            continue;
        }
        for (word, manager) in managers {
            assert_eq!(
                marked_pending(text, word),
                !available(json, manager),
                "{page}: {manager}"
            );
        }
        // A notice that names no manager could not be checked.
        for line in text.lines() {
            let line = line.to_lowercase();
            assert!(
                !line.contains("not yet available")
                    || managers.iter().any(|(word, _)| line.contains(word)),
                "{page}: {line}"
            );
        }
    }
}

#[test]
fn cargo_dist_installers_cover_every_release_target() {
    // spec/cargo-dist rules 1-5.
    let (Some(config), Some(cargo_toml), Some(make_dist), Some(release), Some(dist_wf), Some(spec)) = (
        repository_file("dist-workspace.toml"),
        repository_file("Cargo.toml"),
        repository_file("bin/make-dist"),
        workflow_file("release.yml"),
        workflow_file("dist.yml"),
        repository_file("spec/cargo-dist/index.md"),
    ) else {
        return;
    };
    assert!(config.contains("cargo-dist-version = \"0.33.1\""));
    assert!(config.contains("allow-dirty = [\"ci\"]"));
    assert!(config.contains("source-tarball = false"));
    assert!(cargo_toml.contains("[profile.dist]"));
    for target in [
        "aarch64-apple-darwin",
        "x86_64-apple-darwin",
        "aarch64-unknown-linux-musl",
        "x86_64-unknown-linux-musl",
        "aarch64-pc-windows-msvc",
        "x86_64-pc-windows-msvc",
    ] {
        assert!(config.contains(target), "{target}");
        assert!(make_dist.contains(target), "{target}");
        assert!(builds(&release, target), "{target}");
    }
    let dist_sha = "85bb7c989c9845f0a49fa6dd222cd364620e1c6af083efc7362c7a9919fc3727";
    assert!(release.contains(dist_sha));
    assert!(runs(&release, "bin/make-dist"));
    assert!(release.contains("checker=bin/check-release-binary"));
    for binary in ["loinc", "loinc.exe"] {
        assert!(runs(
            &release,
            &format!(r#"sh "$checker" "$target" "$stage/{binary}""#)
        ));
    }
    assert!(runs(
        &release,
        "sha256sum loinc-cli-* dist-manifest.json sha256.sum >> SHA256SUMS"
    ));
    let (before, after) = release
        .split_once(r#"../source/bin/check-release-assets "${TAG#v}" ."#)
        .expect("verify the final set of release files");
    assert!(before.contains(">> SHA256SUMS"));
    assert!(after.contains("subject-checksums: dist/SHA256SUMS"));
    assert!(after.contains("gh release create"));
    for installer in ["loinc-cli-installer.sh", "loinc-cli-installer.ps1"] {
        assert!(runs(
            &dist_wf,
            &format!(r#"bin/fetch-dist-installer "$VERSION" {installer} "$RUNNER_TEMP""#)
        ));
    }
    assert!(spec.contains("0.33.1"));
    assert!(spec.contains(dist_sha));
    assert!(runs(&dist_wf, &architecture_check("$bin")));
    // spec/tests/optimizations rule 8. Installer jobs also use macOS runners.
    let retry = workflow_file("retry.yml").expect("workspace");
    assert!(dist_wf.lines().any(|line| line == "name: cargo-dist"));
    assert!(
        retry
            .lines()
            .any(|line| line.trim_start().starts_with("workflows:") && line.contains("cargo-dist"))
    );
}

#[test]
fn apt_repository_and_packages_follow_the_apt_spec() {
    // spec/apt rules 1-7.
    let (Some(make_deb), Some(make_repo), Some(test_deb), Some(spec), Some(workflow)) = (
        repository_file("bin/make-deb"),
        repository_file("bin/make-apt-repo"),
        repository_file("bin/test-deb"),
        repository_file("spec/apt/index.md"),
        workflow_file("apt.yml"),
    ) else {
        return;
    };
    let fingerprint = "82BF111F447042D14B08AF68D2724C1A0E3153FD";
    for pair in [
        "amd64:x86_64-unknown-linux-musl",
        "arm64:aarch64-unknown-linux-musl",
    ] {
        assert!(make_deb.contains(pair), "{pair}");
    }
    assert!(make_deb.contains("Version: $version-1"));
    assert!(make_deb.contains(r#"bin/check-release-binary "$triple" "$root/usr/bin/loinc""#));
    assert!(make_repo.contains(fingerprint));
    assert!(make_repo.contains("loinc-archive-keyring.gpg"));
    assert!(make_repo.contains("dists/stable/InRelease"));
    assert!(make_repo.contains("dists/stable/Release.gpg"));
    assert!(test_deb.contains("/src/bin/make-apt-repo"));
    assert!(test_deb.contains(r#"dpkg-query -W -f="\${Version}" loinc)" = "$VERSION-1""#));
    assert!(test_deb.contains(r#"test "$(loinc --version)" = "loinc $VERSION""#));
    assert!(workflow.contains(fingerprint));
    assert!(workflow.contains("ubuntu-latest"));
    assert!(workflow.contains("ubuntu-24.04-arm"));
    assert!(spec.contains(fingerprint));
    assert!(!spec.to_lowercase().contains("not yet published"));
}

#[test]
fn the_release_builds_the_archives_the_winget_manifest_pins() {
    // spec/winget rules 1-2 and 4-5.
    let (Some(script), Some(workflow)) = (
        repository_file("bin/make-winget-manifest"),
        workflow_file("release.yml"),
    ) else {
        return;
    };
    let ci = workflow_file("ci.yml").expect("workspace CI");
    assert!(ci.contains("target-feature=+crt-static"));
    assert!(runs(
        &ci,
        r#"bin/check-release-binary "$target" "target/$target/release/loinc.exe""#
    ));
    for target in ["aarch64-pc-windows-msvc", "x86_64-pc-windows-msvc"] {
        assert!(script.contains(&format!("-{target}.zip")), "{target}");
        assert!(builds(&workflow, target), "{target}");
        assert!(ci.contains(target), "{target}");
    }
    let install = workflow_file("winget.yml").expect("workspace workflow");
    let checker = repository_file(".github/scripts/check-windows-architecture.ps1")
        .expect("workspace installer architecture check");
    assert!(checker.contains("PEHeaders.CoffHeader.Machine"));
    assert!(ci.contains("check-windows-architecture.ps1"));
    assert!(runs(&install, &architecture_check("$bin")));
    assert!(install.contains("MANIFEST: ${{ steps.manifest.outputs.directory }}"));
    assert!(install.contains("path: ${{ steps.manifest.outputs.directory }}"));
    assert!(runs(&install, "gh release download"));
    assert!(install.contains("Get-FileHash -Algorithm SHA256"));
    assert!(install.contains(r#""loinc $env:VERSION" -cne (loinc --version)"#));
    assert!(workflow.contains("target-feature=+crt-static"));
    assert!(runs(&workflow, "sha256sum *.tar.gz *.zip > SHA256SUMS"));
}

#[test]
fn chocolatey_package_pins_the_release_windows_archives() {
    // spec/chocolatey rules 1-5.
    let (Some(script), Some(workflow), Some(choco_wf), Some(spec)) = (
        repository_file("bin/make-choco-package"),
        workflow_file("release.yml"),
        workflow_file("chocolatey.yml"),
        repository_file("spec/chocolatey/index.md"),
    ) else {
        return;
    };
    for target in ["aarch64-pc-windows-msvc", "x86_64-pc-windows-msvc"] {
        assert!(script.contains(&format!("-{target}.zip")), "{target}");
        assert!(builds(&workflow, target), "{target}");
    }
    assert!(script.contains("<id>$id</id>"));
    assert!(script.contains("Install-ChocolateyZipPackage"));
    assert!(script.contains("tools/chocolateyInstall.ps1"));
    assert!(script.contains("tools/VERIFICATION.txt"));
    assert!(script.contains("tools/LICENSE.txt"));
    assert!(choco_wf.contains("default: false"));
    assert!(choco_wf.contains("windows-latest"));
    assert!(choco_wf.contains("windows-11-arm"));
    assert!(runs(&choco_wf, "bin/make-choco-package"));
    assert!(runs(&choco_wf, "choco pack"));
    assert!(runs(&choco_wf, "choco install loinc"));
    assert!(runs(&choco_wf, "choco uninstall loinc"));
    assert!(choco_wf.contains("CHOCOLATEY_API_KEY"));
    assert!(choco_wf.contains("https://push.chocolatey.org/"));
    assert!(runs(&choco_wf, &architecture_check("$installedBin")));
    assert!(choco_wf.contains(r#""loinc $env:VERSION" -cne (loinc --version)"#));
    assert!(spec.contains("CHOCOLATEY_API_KEY"));
}

#[test]
fn scoop_manifest_pins_the_release_windows_archives() {
    // spec/scoop rules 1-4.
    let (Some(script), Some(manifest), Some(workflow), Some(scoop_wf), Some(spec)) = (
        repository_file("bin/make-scoop-manifest"),
        repository_file("scoop-bucket/bucket/loinc.json"),
        workflow_file("release.yml"),
        workflow_file("scoop.yml"),
        repository_file("spec/scoop/index.md"),
    ) else {
        return;
    };
    for target in ["aarch64-pc-windows-msvc", "x86_64-pc-windows-msvc"] {
        assert!(script.contains(&format!("-{target}.zip")), "{target}");
        assert!(manifest.contains(&format!("-{target}.zip\"")), "{target}");
        assert!(builds(&workflow, target), "{target}");
    }
    let hashes: Vec<&str> = manifest
        .lines()
        .filter_map(|line| line.trim().strip_prefix("\"hash\": \""))
        .filter_map(|rest| rest.strip_suffix('"'))
        .collect();
    assert_eq!(hashes.len(), 2);
    assert!(
        hashes
            .iter()
            .all(|h| h.len() == 64 && h.bytes().all(|b| b.is_ascii_hexdigit()))
    );
    assert!(manifest.contains("\"bin\": \"loinc.exe\""));
    assert!(scoop_wf.contains("windows-latest"));
    assert!(scoop_wf.contains("windows-11-arm"));
    assert!(runs(&scoop_wf, "bin/make-scoop-manifest"));
    assert!(runs(&scoop_wf, "scoop install $manifest"));
    assert!(runs(&scoop_wf, "scoop uninstall loinc"));
    assert!(runs(&scoop_wf, &architecture_check("$installedBin")));
    assert!(scoop_wf.contains(r#""loinc $env:VERSION" -cne (loinc --version)"#));
    assert!(spec.contains("make publish-scoop"));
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
fn workflows_pin_what_they_download() {
    // spec/tests/optimizations rules 9 and 11, container rule 6.
    let (Some(ci), Some(choco), Some(scoop), Some(container)) = (
        workflow_file("ci.yml"),
        workflow_file("chocolatey.yml"),
        workflow_file("scoop.yml"),
        workflow_file("container.yml"),
    ) else {
        return;
    };
    assert!(runs(
        &ci,
        "cargo install cargo-llvm-cov --version 0.9.2 --locked"
    ));
    let rustdoc = r#"RUSTDOCFLAGS="-D warnings" cargo doc --no-deps --workspace --all-features"#;
    assert!(runs(&ci, rustdoc), "{rustdoc}");
    assert!(!choco.contains("Invoke-Expression"));
    assert!(!choco.contains("DownloadString"));
    assert!(!scoop.contains("get.scoop.sh"));
    assert!(scoop.contains("Get-FileHash -Algorithm SHA256"));
    assert!(runs(&container, "bin/install-cargo-audit"));
    assert!(container.contains("REQUIRE_CARGO_AUDIT: '1'"));
}

#[test]
fn the_checks_that_block_a_merge_exist() {
    // spec/tests/optimizations rule 12. A renamed job would leave its
    // required check waiting for ever.
    let (Some(ci), Some(macos), Some(container), Some(spec)) = (
        workflow_file("ci.yml"),
        workflow_file("macos.yml"),
        workflow_file("container.yml"),
        repository_file("spec/tests/optimizations/index.md"),
    ) else {
        return;
    };
    for (workflow, job, check) in [
        (&ci, "fmt + clippy + test", "fmt + clippy + test"),
        (&ci, "Test on Windows", "Test on Windows"),
        (
            &ci,
            "Scripts, git hook, and Markdown",
            "Scripts, git hook, and Markdown",
        ),
        (
            &ci,
            "Line coverage of at least 99%",
            "Line coverage of at least 99%",
        ),
        (
            &ci,
            "MSRV (current stable minus 2)",
            "MSRV (current stable minus 2)",
        ),
        (&ci, "Website (check + build)", "Website (check + build)"),
        (&macos, "Test on macOS", "Test on macOS"),
        (
            &container,
            "Podman independence (${{ matrix.os }})",
            "Podman independence (ubuntu-latest)",
        ),
        (
            &container,
            "Podman independence (${{ matrix.os }})",
            "Podman independence (ubuntu-24.04-arm)",
        ),
        (
            &container,
            "Verify transferred bundle (${{ matrix.arch }})",
            "Verify transferred bundle (amd64)",
        ),
        (
            &container,
            "Verify transferred bundle (${{ matrix.arch }})",
            "Verify transferred bundle (arm64)",
        ),
    ] {
        assert!(workflow.contains("pull_request:"), "{check}");
        assert!(
            workflow
                .lines()
                .any(|line| line.trim() == format!("name: {job}")),
            "{check}"
        );
        assert!(spec.contains(&format!("`{check}`")), "{check}");
    }
    assert!(container.contains("os: [ubuntu-latest, ubuntu-24.04-arm]"));
    assert!(container.contains("arch: amd64"));
    assert!(container.contains("arch: arm64"));
}

#[test]
fn containerfile_and_scripts_follow_the_podman_spec() {
    // spec/containerization-with-podman rules 1-8.
    let (Some(cf), Some(ci), Some(wf), Some(exc)) = (
        repository_file("Containerfile"),
        repository_file(".containerignore"),
        workflow_file("container.yml"),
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
    assert!(runs(&wf, "bin/test-container"));
    assert!(runs(&wf, "bin/test-container-runtime"));
    assert!(runs(&wf, "bin/rescan-container"));
    assert!(wf.contains("REQUIRE_FRESH_STORE: '1'"));
    assert!(wf.contains("needs.container.outputs"));
    let runtime = repository_file("bin/test-container-runtime").expect("workspace runtime");
    assert!(runtime.contains("--pull=never"));
    assert!(runs(&wf, "bin/update-container-pins --check"));
    assert!(!wf.contains("uses: docker/"));
    assert!(!wf.contains("uses: google-github-actions/"));

    assert!(exc.contains("\"exceptions\""));
}

#[test]
fn readme_examples_resolve() {
    // spec/11 rules 6, 10 and spec/10 rule 1.
    let dir = std::env::temp_dir().join(format!("loinc-readme-{}", std::process::id()));
    let path = dir.to_str().expect("UTF-8 path");
    assert!(
        loinc(&["fake", "release", path, "--terms", "5000", "--seed", "42"])
            .status
            .success()
    );
    let lookup = loinc(&["lookup", path, "9000000-1", "--format", "json"]);
    std::fs::remove_dir_all(dir).expect("cleanup");
    assert!(lookup.status.success(), "{}", text(&lookup.stderr));
    assert!(text(&lookup.stdout).contains("9000000-1"));
    assert!(include_str!("../README.md").contains("loinc lookup ./fake 9000000-1 --format json"));
    let Some(readme) = repository_file("loinc-fake/README.md") else {
        return;
    };
    for (options, expected) in [
        (vec![], "9008383-3"),
        (vec!["--prefix", "LP"], "LP9008383-0"),
    ] {
        let mut args = vec!["fake", "codes", "--seed", "7", "--count", "3"];
        args.extend(options);
        assert_eq!(text(&loinc(&args).stdout).lines().next(), Some(expected));
        assert!(readme.contains(expected));
    }
}

#[test]
fn early_close_does_not_fail_the_producer() {
    // spec/11 rule 4, container rule 8. Test the CLI directly so the
    // container engine cannot absorb the broken pipe or its exit status.
    use std::io::{BufRead, BufReader};
    let mut child = Command::new(env!("CARGO_BIN_EXE_loinc"))
        .args(["fake", "codes", "--count", "500000", "--seed", "1"])
        .stdout(std::process::Stdio::piped())
        .spawn()
        .expect("start producer");
    let mut reader = BufReader::new(child.stdout.take().expect("pipe"));
    let mut first = String::new();
    reader.read_line(&mut first).expect("read one code");
    drop(reader);
    assert!(child.wait().expect("producer status").success());
    assert_eq!(first.trim().len(), 9);
}

#[test]
#[should_panic(expected = "missing-workspace-page")]
fn missing_workspace_input_is_a_failure() {
    // spec/tests/optimizations rule 2. Use src as a member with a parent
    // Cargo.toml even when these tests run inside the unpacked crate.
    repository_input(
        &std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src"),
        "missing-workspace-page",
    );
}

#[test]
fn standalone_crate_has_no_repository_inputs() {
    // spec/tests/optimizations rule 2
    let temp = std::env::temp_dir().join(format!("loinc-package-{}", std::process::id()));
    let package = temp.join("package");
    std::fs::create_dir_all(&package).expect("create package");
    std::fs::write(package.join("Cargo.toml.orig"), "").expect("marker");
    assert_eq!(repository_input(&package, "README.md"), None);
    std::fs::remove_dir_all(temp).expect("cleanup");
}

#[cfg(windows)]
#[test]
fn suggested_paths_are_literal_in_windows_shells() {
    // spec/11 rule 7. Run the suggestions in the named shells.
    let temp = std::env::temp_dir().join(format!("loinc-windows-{}", std::process::id()));
    std::fs::create_dir(&temp).expect("create fixture");
    let exe = std::path::Path::new(env!("CARGO_BIN_EXE_loinc"));
    let paths = std::env::var_os("PATH").expect("path");
    let path = std::env::join_paths(
        std::iter::once(exe.parent().expect("binary directory").to_owned())
            .chain(std::env::split_paths(&paths)),
    )
    .expect("path");
    for name in ["$HOME's data", "%TEMP% !value!"] {
        let output = Command::new(exe)
            .args(["fake", "release", name, "--terms", "1"])
            .current_dir(&temp)
            .output()
            .expect("create data");
        assert!(output.status.success());
        let suggestions = text(&output.stdout);
        let mut ran = 0_usize;
        let mut ps = false;
        for line in suggestions.lines() {
            match line {
                "PowerShell:" => ps = true,
                "cmd.exe:" => ps = false,
                _ if line.starts_with("  loinc stats ") => {
                    let mut command = if ps {
                        Command::new("pwsh")
                    } else {
                        Command::new("cmd.exe")
                    };
                    if ps {
                        command.args(["-NoProfile", "-Command"]);
                    } else {
                        command.args(["/d", "/v:off", "/c"]);
                    }
                    if ps {
                        command.arg(line.trim());
                    } else {
                        use std::os::windows::process::CommandExt as _;
                        command.raw_arg(line.trim());
                    }
                    let result = command
                        .env("PATH", &path)
                        .current_dir(&temp)
                        .output()
                        .expect("run shell");
                    assert!(result.status.success(), "{}", text(&result.stderr));
                    assert!(text(&result.stdout).starts_with("terms: 1"));
                    ran = ran.checked_add(1_usize).expect("two commands");
                }
                _ => {}
            }
        }
        assert_eq!(ran, if name.contains('%') { 1 } else { 2 });
    }
    std::fs::remove_dir_all(temp).expect("cleanup");
}
