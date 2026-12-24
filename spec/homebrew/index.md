# Homebrew

The `loinc` command installs with Homebrew from the project's own tap,
`loinc-rust/homebrew-tap`: `brew install loinc-rust/tap/loinc`.

1. The formula is `homebrew-tap/Formula/loinc.rb`. It installs a prebuilt `loinc` for macOS and Linux on arm64 and x86_64, pinned by SHA-256, so installing needs no Rust.
2. `.github/workflows/release.yml` builds those archives from a release tag with the committed `Cargo.lock` and attaches them, with `SHA256SUMS`, to the tag's GitHub release. It never replaces the archives of an existing release, so it stops before building when the tag is not `v` followed by the workspace version.
3. `bin/update-formula VERSION` writes the formula from the release's `SHA256SUMS`. After it, commit and run `make publish-tap`.
4. The tap repository is a read-only git subtree export of `homebrew-tap/`, published with `make publish-tap` (as spec/monorepo-github-pages does for the site).
5. After 0.5.1, `release.yml` also signs a build provenance attestation for every archive, before it creates the release: public proof that this repository's workflow built the file, and from which commit. Anyone can check one with `gh attestation verify FILE -R loinc-rust/loinc-rust`. Release by pushing the tag: a run started by hand names the commit of the branch it ran from, not the tag's. To test a change to `release.yml`, run it by hand with `-f release=false`, which builds and creates nothing.

To upgrade: `brew upgrade loinc`. To remove: `brew uninstall loinc`.

The tap needs a `tap` remote:
`git remote add tap git@github.com:loinc-rust/homebrew-tap.git`.
