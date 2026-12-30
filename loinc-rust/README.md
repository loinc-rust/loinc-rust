# loinc-rust

LOINC® for Rust in one dependency: identifiers and names for laboratory tests,
clinical observations, and documents.

```sh
cargo add loinc-rust                     # codes, terms, readers, the store
cargo add loinc-rust --features fake     # plus fictional data
cargo add loinc-rust --features full     # everything
```

```rust
use loinc_rust::prelude::*;

let code: LoincCode = "8480-6".parse()?; // Systolic blood pressure
assert_eq!(code.item(), 8480);
# Ok::<(), loinc_rust::CodeError>(())
```

| Path | Crate | Feature |
|---|---|---|
| `loinc_rust::*` | [`loinc-core`](https://crates.io/crates/loinc-core): codes, terms, readers, the store | always |
| `loinc_rust::fake` | [`loinc-fake`](https://crates.io/crates/loinc-fake): fictional data | `fake` |
| `loinc_rust::cli` | [`loinc-cli`](https://crates.io/crates/loinc-cli): the command line as a library | `cli` |

With no features there are no external dependencies.

To install the `loinc` command: `brew install loinc-rust/tap/loinc` (macOS,
Linux), `sudo apt install loinc` (Debian, Ubuntu, after adding
`https://loinc-rust.github.io/apt`),
`curl --proto '=https' --tlsv1.2 -LsSf https://github.com/loinc-rust/loinc-rust/releases/latest/download/loinc-cli-installer.sh | sh`
(macOS, Linux),
`powershell -ExecutionPolicy Bypass -c "irm https://github.com/loinc-rust/loinc-rust/releases/latest/download/loinc-cli-installer.ps1 | iex"`
(Windows), `winget install loinc` (Windows, not yet available),
`choco install loinc` (Windows, not yet available),
`scoop bucket add loinc-rust https://github.com/loinc-rust/scoop-bucket && scoop install loinc-rust/loinc` (Windows),
or `cargo install loinc-cli`.

Up to 0.3.2 this crate held the logic now in `loinc-core`. It re-exports all
of it, so `use loinc_rust::...` code keeps working.

LOINC® is a registered United States trademark of Regenstrief Institute, Inc.
This project is independent of Regenstrief Institute and ships no LOINC content.
