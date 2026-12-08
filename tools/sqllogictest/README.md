# sqllogictest

The SQL test runner of PintailDB: a port of the C++ baseline's sqllogictest runner. It reads the C++ baseline's
`.test` files (SQL statements and queries with their expected results and errors) and runs them against
pintail, or against the C++ engine as a reference. It is how the port measures how much of the C++ baseline's
SQL behaves the same, and [`known_passing.txt`](known_passing.txt) is the regression gate CI runs.

## Setup

The `.test` files and their data come from a source checkout of the C++ baseline, expected at `../cpp-baseline`
(next to this repository; `--baseline-root` points elsewhere). Use the commit recorded as `CPP_BASELINE` in
[`.github/workflows/ci.yml`](../../.github/workflows/ci.yml); moves to a newer commit are recorded in
[`docs/UPSTREAM_SYNC.md`](../../docs/UPSTREAM_SYNC.md).

## Running

```bash
cargo build --release -p sqllogictest
./target/release/sqllogictest --allow-failures --isolate --timeout 60 --status-out docs/STATUS.md   # everything
./target/release/sqllogictest test/sql/select -v                                                   # one directory, verbose
./target/release/sqllogictest test/sql/function/string/test_concat.test                            # one file
```

Arguments select test files: paths, directories or substrings, relative to the checkout (by default every
`.test` file under `test/`).

| Flag | What it does |
|---|---|
| `-j N` | run N files in parallel |
| `-v` | print the failure message of every failing file |
| `--slow` | also run `.test_slow` files |
| `--isolate`, `--timeout S` | run each file in its own process with a time limit (default 300 s), so a crash or hang fails only that file; use it for full runs |
| `--continue-on-failure` | keep running a file after its first failure, for better statement counts |
| `--allow-failures` | exit successfully even if tests fail; regressions against `--known-passing` still fail |
| `--known-passing FILE` | fail if any file listed in FILE no longer passes |
| `--passing-out FILE` | write the sorted list of passing files |
| `--status-out FILE` | write a per-directory pass-rate table in Markdown, as in [`docs/STATUS.md`](../../docs/STATUS.md) |
| `--engine reference` | run against the C++ engine instead (needs `--features reference`) |
| `--diff-against unoptimized\|reference`, `--diff-out FILE` | also run every statement on a second engine and record where the results differ |

## The regression gate

CI runs the corpus with `--known-passing tools/sqllogictest/known_passing.txt`: every file listed there must
still pass. After a change that makes more files pass, regenerate the list with `--passing-out` and keep the
comment lines at its top (the output has none).

## Names

PintailDB renamed the C++ baseline's own names: its system functions, C API and product name (`pintaildb_*`
for the baseline's). [`src/baseline_names.rs`](src/baseline_names.rs) translates a test's SQL, expected errors
and expected results with the map in
[`third_party/cpp-baseline/names.tsv`](../../third_party/cpp-baseline/names.tsv) before it runs on pintail.
Paths, and the product name where it is a value (a string literal, an expected result), stay as they are, so
a few tests that read the product name as a value fail; they are left out of `known_passing.txt`.

## The reference engine

```bash
cargo build --release -p sqllogictest --features reference
./target/release/sqllogictest --engine reference test/sql/select
```

The first build compiles the C++ engine from source, which takes a while. It links the C++ release that its
`-sys` crate bundles, not the exact baseline commit, so a few hundred files fail because of real version
differences; [`docs/STATUS-reference.md`](../../docs/STATUS-reference.md) records the numbers. Values come
back through the C API's row-based result functions: strings with an embedded NUL come back cut short, and
nested values are rendered by re-running a SELECT with a VARCHAR cast, so they show as NULL in statements
other than SELECT.

## Layout

| File | Holds |
|---|---|
| [`src/bin/sqllogictest.rs`](src/bin/sqllogictest.rs) | the command line, file selection, parallel and isolated runs, the report |
| [`src/parser.rs`](src/parser.rs) | the `.test` file format: statements, queries, loops, `require`, `mode` |
| [`src/runner.rs`](src/runner.rs) | runs a file's records and compares results |
| [`src/engine.rs`](src/engine.rs) | the `Engine` trait, pintail and the reference engine |
| [`src/compare.rs`](src/compare.rs) | how a result is rendered, sorted and hashed before it is compared |
| [`src/diff.rs`](src/diff.rs) | the engine that runs every statement on two engines and records where they differ |
| [`src/report.rs`](src/report.rs) | the summary and the `--status-out` table |
| [`src/baseline_names.rs`](src/baseline_names.rs) | the name translation |

## Testing

```bash
cargo test -p sqllogictest
```
