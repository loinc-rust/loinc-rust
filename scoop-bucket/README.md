# loinc-rust Scoop bucket

Installs the `loinc` command line from [loinc-rust](https://github.com/loinc-rust/loinc-rust) on Windows:

```powershell
scoop bucket add loinc-rust https://github.com/loinc-rust/scoop-bucket
scoop install loinc-rust/loinc
```

Upgrade with `scoop update loinc`, and remove it with `scoop uninstall loinc`.
The manifest installs a prebuilt static binary (Windows x64 and arm64), so
it needs no Rust and no Visual C++ Redistributable. It ships no LOINC® content.

This repository is a read-only export of `scoop-bucket/` in the main
repository. Make changes there.

LOINC® is a registered United States trademark of Regenstrief Institute, Inc.
This project is independent of Regenstrief Institute.
