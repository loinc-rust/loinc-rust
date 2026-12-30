# winget

`winget install loinc` installs the `loinc` command on Windows
from the [Windows Package Manager community repository](https://github.com/microsoft/winget-pkgs).

**Pending Microsoft review** (2026-12-30). Version 0.7.1 installs, runs and uninstalls from
its manifest on x64 and arm64 (rule 4), and the manifest is submitted to
Microsoft as [microsoft/winget-pkgs#515331](https://github.com/microsoft/winget-pkgs/pull/515331).
The install command does not work until they accept it.

1. The package is `loinc-rust.loinc`, with the moniker `loinc`. It is a portable program in a zip, for x64 and arm64, pinned by SHA-256. It installs no LOINC content.
2. `.github/workflows/release.yml` builds both zips with the other archives and lists them in `SHA256SUMS`. The C runtime is linked statically, so `loinc.exe` needs no Visual C++ Redistributable. Check the imported DLLs for both architectures and stop if either binary imports a dynamic C or Visual C++ runtime.
3. `bin/make-winget-manifest VERSION` writes the three manifest files from the release's `SHA256SUMS` to `target/winget/manifests/l/loinc-rust/loinc/VERSION/`, the layout winget-pkgs uses. They are not committed here. Require a numeric `X.Y.Z` version and exactly one 64-digit hexadecimal SHA-256 per Windows archive. Reject malformed or duplicate entries before writing any manifest. Stage all three files together. Preserve the previous version directory on failure, refuse concurrent writes to it and leave other versions and unrelated files untouched.
4. `.github/workflows/winget.yml`, run by hand for a released version, validates the manifest with winget, installs from it, runs `loinc`, and uninstalls it, on x64 and arm64. Validate and upload only the directory printed by the generator. Check the installed executable's PE machine type against the runner architecture before running it. Require the complete `loinc --version` output to equal `loinc VERSION` so that 0.7.10 cannot pass the check for 0.7.1. Pin the installer release and verify both the bundle and dependency archive against recorded SHA-256 values.
5. CI runs the tests on Windows on every push to `main` and pull request. Build and inspect the x64 and arm64 release binaries there so both targets are checked before tagging.

## Publishing

After the release workflow has finished:

```sh
gh workflow run winget.yml -f version=VERSION
bin/make-winget-manifest VERSION
```

When the workflow passes, copy only the three YAML files in the printed
directory to `manifests/l/loinc-rust/loinc/VERSION/` in a branch of a fork
of `microsoft/winget-pkgs`. Other versions can coexist in the local build
tree. If generation was forcibly interrupted, inspect
`target/winget/.manifest-VERSION/old` and the version directory before
retrying. Open a pull request with one version in it, titled
`New package: loinc-rust.loinc version VERSION` the first time and
`Update: loinc-rust.loinc to VERSION` after that. Microsoft asks the author to
sign its Contributor License Agreement on the first one. Its checks and
reviewers decide when the package appears.

When the package is live, remove "not yet available" from the install
directions, set `"available": true` in `llms.json`, and run
`pnpm run locales`. `git grep -il 'not yet available'`
finds them. A test keeps the directions the same everywhere.

## Installing

```powershell
winget install loinc
```

That matches the package's name and moniker. If another package ever takes
either, winget asks which one is meant; `winget install loinc-rust.loinc`
always names this one, so use it in scripts.
