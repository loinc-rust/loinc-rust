# loinc-rust

Rust tooling for [LOINC®](https://loinc.org) (Logical Observation
Identifiers Names and Codes), the international standard for identifying
laboratory tests, clinical observations, and clinical documents.

| Path | What |
|---|---|
| [`loinc-rust/`](loinc-rust) | The `loinc-rust` crate: codes and check digits, the six-axis term model, a `Loinc.csv` reader, and an in-memory store with search |
| [`spec/`](spec) | Project-local rules the code implements and cites |
| [`loinc-rust.github.io/`](loinc-rust.github.io) | The project website (SvelteKit + Lily Design System), published to GitHub Pages |

## Develop

```sh
cargo test
cargo clippy --all-targets -- -D warnings
cargo fmt
```

## Publish

- Crate: `cargo publish -p loinc-rust`
- Website: `make publish` (git subtree split of `loinc-rust.github.io/`,
  pushed to the `pages` remote)

## License

MIT OR Apache-2.0, at your option. The website is Apache-2.0.

LOINC® is a registered United States trademark of Regenstrief Institute,
Inc. This project is an independent work: it is not affiliated with,
endorsed by, or certified by Regenstrief Institute, and it ships no LOINC
content. LOINC content is copyright © Regenstrief Institute, Inc. and the
LOINC Committee, available at no cost under the license at
<https://loinc.org/license>.
