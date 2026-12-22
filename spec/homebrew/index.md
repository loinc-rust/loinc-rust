# Homebrew

The `loinc` command installs with Homebrew from the project's own tap,
`loinc-rust/homebrew-tap`: `brew install loinc-rust/tap/loinc`.

1. The formula is `homebrew-tap/Formula/loinc.rb` in this repository. It builds `loinc-cli` from a release tag's source archive, pinned by SHA-256, with the committed `Cargo.lock`.
2. The tap repository is a read-only git subtree export of `homebrew-tap/`, published with `make publish-tap` (as spec/monorepo-github-pages does for the site).
3. After each release tag is pushed, update the formula's `url` and `sha256`, commit, and publish:
   `curl -sL URL | shasum -a 256`.

The tap needs a `tap` remote:
`git remote add tap git@github.com:loinc-rust/homebrew-tap.git`.
