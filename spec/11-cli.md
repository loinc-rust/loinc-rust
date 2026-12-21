# 11: The `loinc` command line

`loinc-cli` installs one binary, `loinc`. It is a thin layer over
`loinc-rust` and `loinc-random`: domain logic belongs in those crates.

1. Argument parsing uses clap's builder API with default features off and only `std`, `help`, `usage`, and `error-context`: no derive macros, color, suggestions, or terminal detection. clap is the workspace's one external dependency, and only this crate may use it (CLAUDE.md rule 2). Adding a clap feature or any other dependency changes this rule first.
2. Subcommands: `code`, `check-digit`, `lookup`, `search`, `filter`, `stats`, and `random` with `codes`, `table`, and `release`. A `TABLE` argument is a `Loinc.csv` file, or a directory holding `LoincTable/Loinc.csv` or `Loinc.csv`. Every option has a default shown in `--help`; `random` defaults to seed 1, so output is reproducible unless a seed is given.
3. Exit status: 0 on success (including `--help` and `--version`), 1 when a command runs but fails (an invalid code, a code not in the table, an unreadable or malformed file, a refused directory), 2 for a usage error.
4. Output goes to stdout; errors go to stderr as one `error: ...` line. A command that fails part-way, such as `code` with some invalid codes or `lookup` with some missing ones, still prints its report for every input on stdout before failing.
5. `code` prints one `CODE<TAB>KIND<TAB>RESULT` line per input. Kind is `term`, `part`, `answer`, `answer list`, `group`, or `-` when no kind could be read. Term codes use release-aware parsing (spec/01 rule 7) and say when they are published exceptions. Prefixed codes are checked with spec/02 rule 4, and a mismatch names the expected digit.
6. `lookup`, `search`, and `filter` take `--format text|tsv|json`. TSV has a header row and no tab or line break inside a value. JSON is one array of objects with absent optional fields as `null`. Results are in code order (spec/06 rule 1). `filter` compares whole values ignoring ASCII case, and an empty `--method` matches terms without one (spec/06 rule 5).
7. `random release` refuses a directory that exists and is not empty unless `--force` is given. It writes the release layout of spec/10 rule 9 and lists the files it wrote.
8. The library entry point `loinc_cli::run` takes the arguments (without the program name) and returns the output as a string, or a `CliError` that splits into stdout, stderr, and exit status, so every subcommand is testable without spawning the binary.
