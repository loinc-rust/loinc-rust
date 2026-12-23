# loinc-rust Homebrew tap

Installs the `loinc` command line from [loinc-rust](https://github.com/loinc-rust/loinc-rust):

```sh
brew install loinc-rust/tap/loinc
```

After `brew tap loinc-rust/tap`, plain `brew install loinc` works too.
Upgrade with `brew upgrade loinc`, and remove it with `brew uninstall loinc`.
The formula installs a prebuilt binary (macOS and Linux, arm64 and x86_64), so
it needs no Rust. It ships no LOINC® content.

This repository is a read-only export of `homebrew-tap/` in the main
repository. Make changes there.

LOINC® is a registered United States trademark of Regenstrief Institute, Inc.
This project is independent of Regenstrief Institute.
