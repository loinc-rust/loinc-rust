# cargo-dist

[cargo-dist](https://axodotdev.github.io/cargo-dist/) publishes prebuilt shell
and PowerShell installers and `dist-manifest.json` alongside the release
archives on GitHub Releases, so users can install `loinc` with one command
without Rust, Homebrew, apt, or winget.

1. `dist-workspace.toml` and `[profile.dist]` configure `cargo-dist` (`0.33.1`) for `loinc-cli` (`loinc` binary) across the six release targets (`aarch64-apple-darwin`, `x86_64-apple-darwin`, `aarch64-unknown-linux-musl`, `x86_64-unknown-linux-musl`, `aarch64-pc-windows-msvc`, `x86_64-pc-windows-msvc`), installing into `CARGO_HOME` with `install-updater = false` and `allow-dirty = ["ci"]`.
2. Keep `.github/workflows/release.yml` hand-maintained with commit-pinned actions, SLSA build provenance attestations and `loinc-VERSION-TARGET.{tar.gz,zip}` archives for Homebrew and winget. Before packaging each of the six binaries, check the executable format and CPU against its target with `llvm-readobj`. Linux musl executables must have neither a program interpreter nor shared library dependencies. Windows console executables must use a static C runtime. Stop if inspection fails, including for cross-compiled targets.
3. `bin/make-dist VERSION [RELEASE_DIR] [OUT_DIR]` runs `dist` to generate `loinc-cli-installer.sh`, `loinc-cli-installer.ps1`, and `dist-manifest.json`, and repackages the release's binaries verified against a required `SHA256SUMS` into `loinc-cli-TARGET.{tar.xz,zip}` with `.sha256` digests and `sha256.sum`. Generate installers in a fresh directory, fail on any archiving error and list only shipped assets in the manifest. Record each repackaged archive’s SHA-256 in the manifest and embed it in the corresponding installers. Every channel ships the identical binary, and `cargo binstall loinc-cli` can discover `dist-manifest.json` and the `loinc-cli-*` archives. Require a numeric `X.Y.Z` version and exactly one valid SHA-256 entry per input archive. Require `LICENSE-MIT` and `LICENSE-APACHE` in every input archive. Stop on a hashing failure.
4. `.github/workflows/release.yml` downloads `cargo-dist` `v0.33.1` verified against its recorded SHA-256 (`85bb7c989c9845f0a49fa6dd222cd364620e1c6af083efc7362c7a9919fc3727`), runs `bin/make-dist`, records all artifacts including the six `.sha256` files in `SHA256SUMS` for SLSA provenance attestation, and uploads them to the GitHub release without colliding with `loinc-VERSION-*`.
5. `.github/workflows/dist.yml`, run by hand for a published version, verifies `loinc-cli-installer.sh` and `loinc-cli-installer.ps1` against `sha256.sum` and installs and runs `loinc` on macOS, Linux, and Windows (`arm64` and `x86_64`). On all runners, `bin/fetch-dist-installer` requires exactly one valid SHA-256 entry for the exact installer filename before making the downloaded script available to run.

## Archive verification for rule 3

Both installers must verify the downloaded archive before extracting it.
The shell installer uses `sha256sum` or, on systems such as macOS, `shasum -a 256`.
PowerShell uses `Get-FileHash` with the digest for the selected ZIP filename.
Stop on a missing digest, unavailable tool, failed hash command or mismatch.
If the pinned cargo-dist templates change and the checks cannot be inserted
unambiguously before extraction, stop packaging before copying any output.

## Release verification for rule 4

Before attestation, `bin/check-release-assets VERSION DIR` checks a dedicated
release directory. Require exactly the six original archives, the sixteen
cargo-dist files and `SHA256SUMS`, with no extra or hidden files. Recompute
all 22 digests and check the two checksum lists and six individual checksum
files. Match the manifest's tag, version, artifact names, targets and archive
digests to the release. Check that `loinc-cli-installer.sh` and
`loinc-cli-installer.ps1` target `vVERSION`, require checksum verification
before extraction, and embed each repackaged archive's exact SHA-256 digest.
Compare each repackaged executable byte for byte with the original for its
target. Stop before signing or uploading on any mismatch.

Starting with 0.7.1, run the same check after downloading a release into
an empty directory, before publishing the crates. The published 0.7.0
`SHA256SUMS` lists only the six original archives. The verifier needs
`jq`, `tar` with gzip and xz support, `unzip` and either `sha256sum` or
`shasum`.

```sh
version=0.7.1
assets=$(mktemp -d)
gh release download "v$version" --repo loinc-rust/loinc-rust --dir "$assets"
bin/check-release-assets "$version" "$assets"
```

This checks consistency within the release. Verify provenance separately
as described in [Homebrew rule 5](../homebrew/index.md).

## Windows verification for rule 5

Check the installed Windows executable's PE machine type
against the runner architecture before executing it. This catches an x64
build running under emulation on an ARM64 machine.

## Publishing

`.github/workflows/release.yml` builds and attaches the `cargo-dist` artifacts
automatically on every release tag. To verify after a release:

```sh
gh workflow run dist.yml -f version=VERSION
```

To test locally or backfill a release, install `dist` 0.33.1 and `jq`. Use a checkout with the matching workspace version. The script downloads and verifies the release archives by default. A local release directory must include `SHA256SUMS`.

```sh
bin/make-dist VERSION
gh release upload vVERSION target/distrib/VERSION/* -R loinc-rust/loinc-rust
```

## Installing

On macOS and Linux:

```sh
curl --proto '=https' --tlsv1.2 -LsSf https://github.com/loinc-rust/loinc-rust/releases/latest/download/loinc-cli-installer.sh | sh
```

On Windows (PowerShell):

```powershell
powershell -ExecutionPolicy Bypass -c "irm https://github.com/loinc-rust/loinc-rust/releases/latest/download/loinc-cli-installer.ps1 | iex"
```

Re-run the installer command to upgrade. Remove `~/.cargo/bin/loinc` (macOS,
Linux) or `%USERPROFILE%\.cargo\bin\loinc.exe` (Windows) to uninstall.
