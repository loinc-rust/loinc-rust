# Chocolatey

`choco install loinc` installs the `loinc` command on Windows from the
[Chocolatey Community Repository](https://community.chocolatey.org/packages/loinc).

**Published.** Chocolatey approved version 0.7.1 on 2026-12-30. A new version
is installable only after Chocolatey approves it.

1. The package ID is `loinc`. It is a portable command-line program distributed as a zip for Windows x64 (`x86_64-pc-windows-msvc`) and arm64 (`aarch64-pc-windows-msvc`), pinned by SHA-256. It installs no LOINC content.
2. `.github/workflows/release.yml` builds both Windows zips with a statically linked C runtime (`+crt-static`) and lists them in `SHA256SUMS`. No Visual C++ Redistributable is required.
3. `bin/make-choco-package VERSION [SHA256SUMS]` writes the Chocolatey package sources from the release's `SHA256SUMS` to `target/chocolatey/loinc/VERSION/`: `loinc.nuspec`, `tools/chocolateyInstall.ps1`, `tools/VERIFICATION.txt`, and `tools/LICENSE.txt`. They are not committed here. Require a numeric `X.Y.Z` version and exactly one 64-digit hexadecimal SHA-256 per Windows archive. Reject malformed or duplicate entries before writing any file. Stage all files together, preserve the previous version directory on failure, refuse concurrent writes to it, and leave other versions and unrelated files untouched. `tools/chocolateyInstall.ps1` selects the native `arm64` or `x64` zip at install time, refuses 32-bit `x86`, and verifies the archive with `Install-ChocolateyZipPackage` using SHA-256.
4. `.github/workflows/chocolatey.yml`, run by hand for a released version, packs `loinc.VERSION.nupkg` with `choco pack`, installs it locally from the generated directory, checks the installed executable's PE machine type against the runner architecture, runs `loinc check-digit 8480`, requires the complete `loinc --version` output to equal `loinc VERSION`, runs `loinc` with no arguments, and uninstalls it cleanly on both `windows-latest` (x64) and `windows-11-arm` (arm64).
5. Publishing to `https://push.chocolatey.org/` is opt-in (`-f publish=true`, defaulting to `false`), runs only after both x64 and arm64 verification jobs pass, and requires the `CHOCOLATEY_API_KEY` repository secret. If the secret is missing or push fails, the job fails rather than working around it.
6. Every page with install directions says that `choco install loinc` is not yet available exactly when `loinc-rust.github.io/static/llms.json` records Chocolatey as `"available": false`.

## Publishing

After the release workflow has finished, verify the package on both Windows
architectures first:

```sh
gh workflow run chocolatey.yml -f version=VERSION
```

Once verified, publish the `.nupkg`. This needs the `CHOCOLATEY_API_KEY`
repository secret:

```sh
gh workflow run chocolatey.yml -f version=VERSION -f publish=true
```

You can also pack and push locally on Windows:

```powershell
bin/make-choco-package VERSION
choco pack target/chocolatey/loinc/VERSION/loinc.nuspec --outputdirectory target/chocolatey/loinc/VERSION
choco push target/chocolatey/loinc/VERSION/loinc.VERSION.nupkg --source https://push.chocolatey.org/ --api-key $env:CHOCOLATEY_API_KEY
```

If generation is forcibly interrupted, inspect
`target/chocolatey/.package-VERSION/old` and the version directory before
retrying.

## Installing

```powershell
choco install loinc
```

To upgrade or uninstall:

```powershell
choco upgrade loinc
choco uninstall loinc
```
