# Scoop

`scoop install loinc-rust/loinc` (after `scoop bucket add loinc-rust https://github.com/loinc-rust/scoop-bucket`)
installs the `loinc` command on Windows from the
[loinc-rust Scoop bucket](https://github.com/loinc-rust/scoop-bucket).

1. The bucket is `scoop-bucket/` in this repository, exported as a git subtree to `loinc-rust/scoop-bucket` with `make publish-scoop`. The manifest is `scoop-bucket/bucket/loinc.json`. It installs the prebuilt `loinc.exe` zip for Windows x64 (`64bit`) and arm64 (`arm64`), pinned by SHA-256, and includes no LOINC content.
2. `.github/workflows/release.yml` builds both Windows zips (`x86_64-pc-windows-msvc` and `aarch64-pc-windows-msvc`) with a statically linked C runtime (`+crt-static`) and lists them in `SHA256SUMS`. No Visual C++ Redistributable is required.
3. `bin/make-scoop-manifest VERSION [SHA256SUMS]` writes `scoop-bucket/bucket/loinc.json` from the release's `SHA256SUMS`. Require a numeric `X.Y.Z` version and exactly one 64-digit hexadecimal SHA-256 per Windows archive. Reject malformed or duplicate entries before writing the manifest. Stage the manifest in a private temporary directory, refuse concurrent writes, and preserve the previous manifest on failure.
4. `.github/workflows/scoop.yml`, run by hand for a released version (`gh workflow run scoop.yml -f version=VERSION`), generates the manifest, installs `loinc` with Scoop, checks the installed executable's PE machine type against the runner architecture (`.github/scripts/check-windows-architecture.ps1`), runs `loinc check-digit 8480`, requires the complete `loinc --version` output to equal `loinc VERSION`, runs `loinc` with no arguments, and uninstalls it cleanly on both `windows-latest` (x64) and `windows-11-arm` (arm64).

## Publishing

After the release workflow has finished:

```sh
bin/make-scoop-manifest VERSION
git add scoop-bucket/bucket/loinc.json
git commit -m "Update Scoop manifest to VERSION"
# merge via pull request, then export the bucket subtree:
make publish-scoop
gh workflow run scoop.yml -f version=VERSION
```

Requires a `scoop` remote pointing to `git@github.com:loinc-rust/scoop-bucket.git`:

```sh
git remote add scoop git@github.com:loinc-rust/scoop-bucket.git
```

## Installing

```powershell
scoop bucket add loinc-rust https://github.com/loinc-rust/scoop-bucket
scoop install loinc-rust/loinc
```

To upgrade or uninstall:

```powershell
scoop update loinc
scoop uninstall loinc
```
