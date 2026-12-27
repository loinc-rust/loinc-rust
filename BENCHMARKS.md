# Benchmarks

Measurements for task T7 in [`spec/lessons/ferrohealth`](spec/lessons/ferrohealth/tasks.md):
search cost, and whether a search index is worth it. Re-run with
`cargo run --release --example search_bench` (synthetic table) or
`cargo run --release --example search_bench -- path/to/Loinc.csv` (a real
release). Prefix `/usr/bin/time -l` for peak memory on macOS.

## 2026-12-27 full JSON export on LOINC 2.83

For `loinc filter TABLE --format json` with 112,405 terms, the
[December 26 audit](docs/audits/2026-12-26.md) measured a peak of
714,309,632 bytes (681.2 MiB) on macOS. The release build with streamed
output peaked at 328,040,448 bytes (312.8 MiB) in one run of
`/usr/bin/time -l target/release/loinc filter TABLE --format json >/dev/null`.
The CLI now writes each term as it renders it. Sorting still requires the
selected terms in memory. Use a limit or raise the container memory budget
for a large export. These are host measurements.

## 2026-12-25 limited CLI queries on LOINC 2.83

The [audit](docs/audits/2026-12-25.md#memory-use) measured the locked release
binary on macOS with Rust 1.100.1. I repeated each command on the same
112,405 terms, discarding stdout and recording peak resident memory with
`wait4`. Each cell represents one process.

| Command | Before (MiB) | After (MiB) |
| --- | ---: | ---: |
| `stats TABLE` | 6.59 | 6.62 |
| `filter TABLE --limit 1` | 313.23 | 6.14 |
| `filter TABLE --status active --limit 1` | 282.86 | 5.84 |
| `search TABLE glucose --limit 1` | 312.41 | 6.70 |

The store retains the lowest matching codes up to the limit. It still
tracks discarded codes to detect duplicates and checks the entire input
for row errors (spec/06 rule 7). Memory therefore grows with the number
of distinct codes even for a small limit.

## 2026-12-23: one-off `loinc` queries, LOINC 2.83

Task T22: `lookup`, `filter`, and `stats` now keep only the terms they need
(`LoincStore::from_reader_filtered`, spec/06 rule 7). Output is byte for byte
the same.

- Source: `LoincTable/Loinc.csv` from LOINC 2.83 (112,405 terms, kept outside git).
- Machine: Apple M4 Max, 128 GB; release profile. One run each with
  `/usr/bin/time -l`. The machine was busy, so this compares instructions
  retired, which load does not affect, and not elapsed time.

| Command | Peak memory before | after | Instructions before | after |
| --- | ---: | ---: | ---: | ---: |
| `stats` | 328 MB | 7 MB | 9.52 billion | 7.25 billion |
| `lookup` (three codes) | 328 MB | 7 MB | 9.44 billion | 7.19 billion |
| `filter --class CHEM --format tsv` | 329 MB | 37 MB | 9.50 billion | 7.52 billion |
| `filter --format json` (every term) | 715 MB | 714 MB | 18.05 billion | 18.05 billion |
| `search glucose` (unchanged) | 328 MB | 328 MB | 9.47 billion | 9.44 billion |

## 2026-12-15: LOINC 2.83 release, 112,405 terms

- Source: `LoincTable/Loinc.csv` from LOINC 2.83 (84,205,426 bytes, 112,405 terms, kept outside git).
- Machine: Apple M4 Max, 128 GB; rustc 1.100.1; release profile.
- Each query time is the mean of 20 runs.

```text
source: Loinc_2.83/LoincTable/Loinc.csv (84205426 bytes)
build: release
load: 416.855166ms for 112405 terms
get_str: 179ns per lookup (10000 of 10000 found)
with_part(Component, glucose): 1.793083ms, 99 terms
in_class(chem): 1.997541ms, 10872 terms
search_index build: 870.756125ms

query                       results         scan        index  same
"glucose"                      1027   9.309277ms     61.475µs  yes
"glucose serum"                 688     9.4927ms     86.322µs  yes
"GLUCOSE Urine"                 114   9.987937ms     53.512µs  yes
"ose ser"                      1811   11.13837ms    111.429µs  yes
"hemoglobin a1c"                 14  10.715943ms      2.952µs  yes
"haemoglobin"                   477   9.934635ms     53.197µs  yes
"8480-6"                          1   9.332295ms      1.704µs  yes
"bp"                           1637   9.241914ms   8.000893ms  yes
"na"                          64353   9.354275ms   7.735366ms  yes
"systolic blood pressure"       122   9.925356ms     90.779µs  yes
"zzzz-no-match"                   0    8.98537ms        514ns  yes
""                                0         10ns         12ns  yes
           544587776  maximum resident set size
```

| | Without index | With index |
| --- | --- | --- |
| Peak resident memory | 415 MB | 545 MB |
| Extra build time | none | 871 ms |

## 2026-12-08: synthetic table, 110,000 terms

- Source: `search_bench`'s generated table: a release's size and shape (LOINC-like
  components, systems, methods, classes, synonyms, plus a long tail of made-up
  words), 18.6 MB of CSV. Not LOINC content, and not yet checked against a real release.
- Machine: Apple M4 Max, 128 GB; rustc 1.100.1; release profile.
- Each query time is the mean of 20 runs.

```text
source: synthetic, 110000 terms (18643966 bytes)
build: release
load: 152.052167ms for 110000 terms
get_str: 199ns per lookup (10000 of 10000 found)
with_part(Component, glucose): 2.165375ms, 4664 terms
in_class(chem): 2.36075ms, 18353 terms
search_index build: 229.259916ms

query                       results         scan        index  same
"glucose"                      4664   4.164483ms    299.027µs  yes
"glucose serum"                 756   4.272833ms     179.91µs  yes
"GLUCOSE Urine"                 788   4.403566ms      185.8µs  yes
"ose ser"                      1460   4.475975ms    144.302µs  yes
"hemoglobin a1c"               4517    4.25801ms    486.102µs  yes
"haemoglobin"                 18387   4.293333ms   2.570579ms  yes
"8480-6"                          1    3.81121ms      1.937µs  yes
"bp"                          36843   4.230689ms   3.183137ms  yes
"na"                          20149   4.274887ms    3.01132ms  yes
"systolic blood pressure"         0   3.963214ms        560ns  yes
"zzzz-no-match"                   0   3.460768ms        354ns  yes
""                                0          6ns         10ns  yes
           204111872  maximum resident set size
```

| | Without index | With index |
| --- | --- | --- |
| Peak resident memory | 154 MB | 204 MB |
| Extra build time | none | 229 ms |

### Reading

- Plain search scans every term: about 4 ms a query, whatever the query.
- The index is 15 to 30 times faster for selective queries (0.14 to 0.5 ms)
  and near-instant for a code or a query with no match. Very common short
  words (`bp`, `na`) gain little, because almost every term is a candidate
  and each is still checked.
- It costs about 230 ms to build and about 50 MB of memory.
- For every query, the index returned exactly the scan's results in the same
  order (the `same` column; `tests/search_index.rs` checks this too).

### Decision

`LoincStore::search` stays a scan. `LoincStore::search_index()` is opt-in, for
callers that search many times, such as a server or an interactive picker; a
one-off command-line lookup should keep using `search`. On LOINC 2.83 (112,405
terms), plain search takes ~9–11 ms per query, while `search_index()` cuts
selective queries to 0.05–0.11 ms at a cost of ~871 ms build time and ~130 MB
extra peak RSS (415 MB vs 545 MB). Revisit when a caller states a specific
latency and memory budget.
