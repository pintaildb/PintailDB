# sqllogictest

PintailDB's SQL test runner. It runs `.test` files, which hold SQL statements and queries with their expected
results and errors, against PintailDB and records which files pass. The files come from a test-suite checkout at
`../cpp-baseline` (set another path with `--baseline-root`). [`known_passing.txt`](known_passing.txt) is the CI
regression gate: every file listed there must still pass.

## Running

```bash
cargo build --release -p sqllogictest
./target/release/sqllogictest test/sql/select -v
```

## Files

| File | What it does |
|---|---|
| `src/lib.rs` | `discover`: finds the `.test` files that match the given paths or patterns; declares the modules |
| `src/bin/sqllogictest.rs` | the command line: file selection, parallel and isolated runs, differential runs, the summary and the gate check |
| `src/parser.rs` | `TestFile`, `Record`, `ExpectedResult`, `SortStyle`: parses the `.test` format (statements, queries, loops, `require`, `mode`) |
| `src/runner.rs` | `run_file`, `RunConfig`, `Outcome`: runs a file's records against an engine and compares the results |
| `src/engine.rs` | the `Engine`, `Database` and `Connection` traits and `PintailEngine`; the optional `reference` feature adds a second engine |
| `src/compare.rs` | `convert_result`, `sort_values`, `hash_values`, `values_equal`: renders, sorts and hashes results before comparing them |
| `src/diff.rs` | `DiffEngine`, `DiffOptions`: runs every statement on two engines (for example with the optimizer off) and records where results differ |
| `src/report.rs` | `totals`, `status_markdown`, `passing_list`, `regressions`: the summary, the per-directory status table and the known-passing check |
| `src/baseline_names.rs` | `translate_sql`, `translate_result`: renames function, C API and product names in a test's SQL and expected output to PintailDB's |
| `tests/mock_engine.rs` | drives the runner end to end with a scripted engine |
| `known_passing.txt` | the sorted list of test files that must pass in CI |
