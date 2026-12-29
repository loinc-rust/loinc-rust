# Homebrew

The `loinc` command installs with Homebrew from the project's own tap,
`loinc-rust/homebrew-tap`: `brew install loinc-rust/tap/loinc`.

1. The formula is `homebrew-tap/Formula/loinc.rb`. It installs a prebuilt `loinc` for macOS and Linux on arm64 and x86_64, pinned by SHA-256, so installing needs no Rust.
2. `.github/workflows/release.yml` builds those archives from a release tag with the committed `Cargo.lock` and attaches them, with `SHA256SUMS`, to the tag's GitHub release. It never replaces the archives of an existing release, so it stops before building when the tag is not `v` followed by the workspace version. Manual runs default to build-only. Publication requires the workflow commit, the resolved tag and every build checkout to match.
3. `bin/update-formula VERSION` writes the formula from the release's archives, checked against its `SHA256SUMS`, and the bottles of rule 6. It is not edited by hand. Require a numeric `X.Y.Z` version and exactly one valid SHA-256 entry per archive. Stage the complete formula and all four bottles before updating either destination. Reject concurrent updates to the same checkout. A failed hash, packaging step or formula replacement must leave the previous formula intact and no new bottles in the output directory.
4. The tap repository is a read-only git subtree export of `homebrew-tap/`, published with `make publish-tap` (as spec/monorepo-github-pages does for the site).
5. After 0.5.1, `release.yml` also signs a build provenance attestation for every archive, before it creates the release: public proof that this repository's workflow built the file, and from which commit. Anyone can check one with `gh attestation verify FILE -R loinc-rust/loinc-rust`. Push the tag to release. Manual publication requires `-f release=true` and a workflow ref pointing at the tagged commit.
6. The formula has a bottle for each of the four platforms, holding the release's own binary. Without one Homebrew counts the formula as a build from source, and refuses to install it on a Mac whose Command Line Tools are out of date. The bottles are assets of the release `loinc-VERSION` of the tap repository. The macOS ones are tagged `big_sur` (macOS 11), the oldest version Homebrew names and the oldest the arm64 binary supports; newer versions use them too. A bottle does not name the user who built it, and building it again on the same system gives the same file (from 0.6.1; the 0.6.0 bottles carry the date they were built). Published bottles are never replaced, because the formula pins their checksums.
7. `.github/workflows/homebrew.yml`, run by hand for a published version, installs it from the tap on macOS and Linux, each on arm64 and x86-64, checks that Homebrew poured the bottle, runs the formula's test, and uninstalls it. Verify the fallback installer against its pinned commit and SHA-256 before execution.

## Publishing

Verify and package the same staged files, even when the caller supplies
a local release directory. Each archive must contain exactly one copy each of `loinc`,
`LICENSE-APACHE` and `LICENSE-MIT` as nonempty regular files. Build each
bottle from these files and the embedded formula in a fixed order. Check
that the packed executable matches the input byte for byte before recording
the bottle checksum.

The temporary directory `target/homebrew/.update-formula` reserves the
checkout. After a forced termination, inspect the staged files, the version
directory and the formula before clearing the reservation.

After the release workflow has finished:

```sh
bin/update-formula VERSION
gh release create loinc-VERSION target/homebrew/VERSION/* -R loinc-rust/homebrew-tap \
  --title "loinc VERSION" --notes "Homebrew bottles. Install with: brew install loinc-rust/tap/loinc"
# Commit the formula to main, then:
make publish-tap
gh workflow run homebrew.yml -f version=VERSION
```

Create the tap's release first: the formula names files that must exist.

## Installing

To upgrade: `brew upgrade loinc`. To remove: `brew uninstall loinc`.

The tap needs a `tap` remote:
`git remote add tap git@github.com:loinc-rust/homebrew-tap.git`.
