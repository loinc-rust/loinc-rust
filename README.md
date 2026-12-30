# loinc-rust

Rust tooling for [LOINC®](https://loinc.org) (Logical Observation
Identifiers Names and Codes), the international standard for identifying
laboratory tests, clinical observations, and clinical documents.

| Path | What |
|---|---|
| [`loinc-rust/`](loinc-rust) | The `loinc-rust` crate: everything in one dependency, behind features |
| [`loinc-core/`](loinc-core) | The `loinc-core` crate (the logic in `loinc-rust` up to 0.3.2): codes and check digits, the six-axis term model, `Loinc.csv`, Part, and answer-list readers, and an in-memory store with search |
| [`loinc-fake/`](loinc-fake) | The `loinc-fake` crate: seeded, deterministic, fictional LOINC-shaped codes, tables, and release directories for tests and demos |
| [`loinc-cli/`](loinc-cli) | The `loinc-cli` crate: the `loinc` command line (validate, check digits, lookup, search, filter, stats, fake data) |
| [`spec/`](spec) | Project-local rules the code implements and cites |
| [`skills/`](skills) | Agent skills: [using the crate](skills/loinc-rust-skill/SKILL.md), [maintaining it](skills/loinc-rust-maintainer-skill/SKILL.md) |
| [`loinc-rust.github.io/`](loinc-rust.github.io) | The project website (SvelteKit + Lily Design System), published to GitHub Pages |

## Try it without a LOINC account

Install the `loinc` command:

```sh
brew install loinc-rust/tap/loinc   # macOS, Linux
sudo apt install loinc              # Debian, Ubuntu (add the apt repository first; see loinc-cli/README.md#install)
curl --proto '=https' --tlsv1.2 -LsSf https://github.com/loinc-rust/loinc-rust/releases/latest/download/loinc-cli-installer.sh | sh
powershell -ExecutionPolicy Bypass -c "irm https://github.com/loinc-rust/loinc-rust/releases/latest/download/loinc-cli-installer.ps1 | iex"
winget install loinc                # Windows: not yet available, use the PowerShell installer or Cargo
choco install loinc                 # Windows (Chocolatey): not yet available, use the PowerShell installer or Cargo
scoop bucket add loinc-rust https://github.com/loinc-rust/scoop-bucket && scoop install loinc-rust/loinc  # Windows (Scoop)
cargo install loinc-cli             # any system with Rust
```

The [`loinc-cli` README](loinc-cli/README.md#install) covers adding the
Debian/Ubuntu `apt` repository (`https://loinc-rust.github.io/apt`), upgrading,
and uninstalling. Then:

```sh
loinc fake release ./fake --terms 2000 --seed 7   # fictional data
loinc search ./fake glucose serum
loinc code 8480-6 LP14082-9
```

## Develop

```sh
make install-hooks                      # install .githooks/ once per clone
make smoke                              # fast local CI gate
make ci-fast                            # full tests, doctests, rustdoc, site checks
cargo test
cargo clippy --all-targets -- -D warnings
cargo fmt
make ci-minimum-supported-rust-version  # Rust N-2 and N-1
make test-container                     # rootless Podman OCI build, scan, verify, smoke tests
make test-coverage                      # cargo-llvm-cov
make test-benchmarks                    # see BENCHMARKS.md
cargo run --release --example check_release -- VERSION path/to/Loinc.csv
cargo run -p loinc-cli -- fake release ./fake   # the loinc binary
```

See [CONTRIBUTING.md](CONTRIBUTING.md) and [SECURITY.md](SECURITY.md).

## Publish

- Crates, in dependency order: `cargo publish -p loinc-core`, then
  `-p loinc-fake`, `-p loinc-cli`, then `-p loinc-rust` (`make publish-crate`)
- Website: `make publish` (git subtree split of `loinc-rust.github.io/`,
  pushed to the `pages` remote)
- apt repository: `bin/make-deb target/debian/VERSION`,
  `APT_SIGNING_KEY=82BF111F447042D14B08AF68D2724C1A0E3153FD bin/make-apt-repo target/debian/VERSION ../apt`,
  and push `loinc-rust/apt` (see [`spec/apt/index.md`](spec/apt/index.md))
- Shell and PowerShell installers (`cargo-dist`): built and attached by
  `.github/workflows/release.yml` via `bin/make-dist` (see
  [`spec/cargo-dist/index.md`](spec/cargo-dist/index.md))
- Chocolatey: `gh workflow run chocolatey.yml -f version=VERSION` (and
  `-f publish=true` once `CHOCOLATEY_API_KEY` is configured; see
  [`spec/chocolatey/index.md`](spec/chocolatey/index.md))
- Scoop bucket: `bin/make-scoop-manifest VERSION`, commit
  `scoop-bucket/bucket/loinc.json`, `make publish-scoop`, and
  `gh workflow run scoop.yml -f version=VERSION` (see
  [`spec/scoop/index.md`](spec/scoop/index.md))

## License

MIT OR Apache-2.0, at your option. The website is Apache-2.0.

LOINC® is a registered United States trademark of Regenstrief Institute,
Inc. This project is an independent work: it is not affiliated with,
endorsed by, or certified by Regenstrief Institute, and it ships no LOINC
content. LOINC content is copyright © Regenstrief Institute, Inc. and the
LOINC Committee, available at no cost under the license at
<https://loinc.org/license>.
