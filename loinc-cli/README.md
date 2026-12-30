# loinc-cli

The `loinc` command line for LOINC®: validate codes, compute check digits,
look up, search, filter, and summarize `Loinc.csv`, and generate fictional
LOINC-shaped releases to try it all without a LOINC download.

## Install

| With | On | Command |
|---|---|---|
| [Homebrew](https://brew.sh) | macOS, Linux | `brew install loinc-rust/tap/loinc` |
| [apt](https://loinc-rust.github.io/apt/) | Debian, Ubuntu | `sudo apt install loinc` (after adding the repository below) |
| [Shell (`cargo-dist`)](https://github.com/loinc-rust/loinc-rust/releases/latest) | macOS, Linux | `curl --proto '=https' --tlsv1.2 -LsSf https://github.com/loinc-rust/loinc-rust/releases/latest/download/loinc-cli-installer.sh \| sh` |
| [PowerShell (`cargo-dist`)](https://github.com/loinc-rust/loinc-rust/releases/latest) | Windows | `powershell -ExecutionPolicy Bypass -c "irm https://github.com/loinc-rust/loinc-rust/releases/latest/download/loinc-cli-installer.ps1 \| iex"` |
| [winget](https://learn.microsoft.com/windows/package-manager/winget/) | Windows | `winget install loinc` (not yet available) |
| [Chocolatey](https://community.chocolatey.org/packages/loinc) | Windows | `choco install loinc` (not yet available) |
| [Scoop](https://scoop.sh) | Windows | `scoop bucket add loinc-rust https://github.com/loinc-rust/scoop-bucket && scoop install loinc-rust/loinc` |
| [Cargo](https://doc.rust-lang.org/cargo/) | any, with Rust | `cargo install loinc-cli` |

Each installs the `loinc` command. Homebrew, apt, the `cargo-dist`
installers, winget, Chocolatey, and Scoop install a prebuilt binary, for
arm64 and x86_64, so they need no Rust.

On Debian and Ubuntu, add the signed apt repository once (OpenPGP fingerprint
`82BF111F447042D14B08AF68D2724C1A0E3153FD`):

```sh
sudo install -d -m 755 /etc/apt/keyrings
sudo curl -fsSL https://loinc-rust.github.io/apt/loinc-archive-keyring.gpg -o /etc/apt/keyrings/loinc.gpg
echo "deb [signed-by=/etc/apt/keyrings/loinc.gpg] https://loinc-rust.github.io/apt stable main" | sudo tee /etc/apt/sources.list.d/loinc.list
sudo apt update
sudo apt install loinc
```

**winget and Chocolatey are not yet available.** Both need repository
approval first. Until then, use the PowerShell installer or Cargo on Windows.

| | Upgrade | Uninstall |
|---|---|---|
| Homebrew | `brew upgrade loinc` | `brew uninstall loinc` |
| apt | `sudo apt update && sudo apt install --only-upgrade loinc` | `sudo apt remove loinc` |
| Shell (`cargo-dist`) | re-run the installer script | `rm ~/.cargo/bin/loinc` |
| PowerShell (`cargo-dist`) | re-run the installer script | `Remove-Item "$env:USERPROFILE\.cargo\bin\loinc.exe"` |
| winget | `winget upgrade loinc` | `winget uninstall loinc` |
| Chocolatey | `choco upgrade loinc` | `choco uninstall loinc` |
| Scoop | `scoop update loinc` | `scoop uninstall loinc` |
| Cargo | `cargo install loinc-cli` | `cargo uninstall loinc-cli` |

In scripts, use winget's full identifier, which is never ambiguous:
`winget install --id loinc-rust.loinc --exact`.

## No data needed

```console
$ loinc code 8480-6 LP14082-9 8480-5
8480-6     term    valid
LP14082-9  part    valid
8480-5     term    invalid: LOINC check digit is 5, expected 6
error: 1 of 3 codes is not valid

$ loinc check-digit 8480 2345
8480-6
2345-7

$ loinc check-digit --prefix LP 14082
LP14082-9
```

(Columns are tab-separated; shown aligned here.)

## With a LOINC table

`TABLE` is `Loinc.csv`, or a release directory holding
`LoincTable/Loinc.csv`. Download the real one (free, with an account) from
<https://loinc.org/downloads/>, or generate a fictional one:

```sh
loinc fake release ./fake --terms 5000 --seed 42

loinc stats  ./fake
loinc search ./fake glucose serum --limit 10
loinc lookup ./fake 9000000-1 --format json
loinc filter ./fake --system Urine --scale Ord --format tsv > urine.tsv
loinc filter ./fake --class CHEM --status active
```

Search and filter validate the whole table, keep the selected terms in code order, and stream the output. Use `--limit` for a bounded selection. For a full export, increase the container memory limit to fit the table. Even with streamed output, all 112,405 terms in release 2.83 used about 313 MiB in a macOS test. The default 256 MiB container profile is intended for smaller selections. A CSV record larger than 1 MiB stops the reader.

## Subcommands

| Subcommand | What it does |
|---|---|
| `code <CODE>...` | validate term codes and `LP`/`LA`/`LL`/`LG` codes |
| `check-digit <ITEM>... [--prefix LP]` | print complete codes with their check digits |
| `lookup <TABLE> <CODE>...` | every field of some terms |
| `search <TABLE> <WORD>...` | terms whose code, names, synonyms, or component match every word |
| `filter <TABLE> [--component V] [--property V] [--time V] [--system V] [--scale V] [--method V] [--class V] [--status S]` | terms by value, ignoring case |
| `stats <TABLE>` | counts by status, class type, scale, and class |
| `fake codes [--count N] [--prefix LP] [--seed S]` | fictional codes, one per line |
| `fake table [--terms N] [--output FILE] [--force] [--seed S]` | a fictional `Loinc.csv` |
| `fake release <DIR> [--terms N] [--answer-lists N] [--force] [--seed S]` | a fictional release directory |

`lookup`, `search`, and `filter` take `--format text|tsv|json` and
(`search`, `filter`) `--limit N`. `fake table` and `fake release` take
`--method-percent` and `--inactive-percent`. `loinc help <SUBCOMMAND>`
shows everything.

With a positive `--limit`, search and filter keep the lowest matching codes
up to that limit. They still check the entire table for errors and duplicates.

Use an empty or new directory for `fake release` and a new file for
`fake table --output`. Pass `--force` to replace existing output.
The release writer stages all six files in `.loinc-staging` within the
destination directory and restores replaced files if publication fails.
An interrupted write can leave this directory behind. Once the writer
has stopped, inspect it for `old-*` backups before retrying.

Library callers using `loinc_cli::run` should pass `--seed` for reproducible output. To capture an automatically chosen seed, use `run_with_notes` and keep both the summary and the notes.

Each `fake` run picks a random seed and says which, on stderr when stdout is
the data. To repeat a run exactly, give `--seed` and the same options:

```console
$ loinc fake codes --count 2
9068084-4
9479076-3
note: random seed 3350853200; repeat this run with --seed 3350853200
$ loinc fake codes --count 2 --seed 3350853200
9068084-4
9479076-3
```

Exit status: `0` success, `1` the command failed (the report for the
inputs that succeeded is still printed), `2` usage error
([spec/11](../spec/11-cli.md)).

## From Rust

`loinc_cli::run` takes the arguments and returns the output as a string,
so you can embed or test the command line without spawning it:

```rust
let out = loinc_cli::run(&["check-digit".into(), "8480".into()])?;
assert_eq!(out, "8480-6\n");
# Ok::<(), loinc_cli::CliError>(())
```

See `cargo run -p loinc-cli --example embed`.

## Dependencies

[clap](https://crates.io/crates/clap) (builder API, default features off) is
the workspace's one external dependency. The libraries it wraps,
`loinc-core` and `loinc-fake`, have none.

## License

MIT OR Apache-2.0, at your option.

LOINC® is a registered United States trademark of Regenstrief Institute,
Inc. This project is an independent work: it is not affiliated with,
endorsed by, or certified by Regenstrief Institute, and it ships no LOINC
content.
