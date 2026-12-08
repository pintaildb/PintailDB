# PintailDB

PintailDB is an analytical SQL database engine written in Rust. It is a port of
[DuckDB](https://duckdb.org) ([source](https://github.com/duckdb/duckdb)), the in-process analytical database
by DuckDB Labs and its contributors, from C++ to Rust: its SQL dialect, database file format, C API and test
suite come from DuckDB, and the C++ code it was ported from is DuckDB's, under DuckDB's MIT licence.
PintailDB is not affiliated with or endorsed by DuckDB Labs or the DuckDB Foundation.

It runs in your process, like SQLite, but is built for analytics: columnar storage, vectorized execution
on all cores, and queries that spill to disk when they outgrow memory.

## Features

- **SQL:** a large analytical dialect: joins of every kind, window functions, CTEs (recursive too),
  correlated subqueries, `PIVOT`/`UNPIVOT`, `QUALIFY`, lambdas, list, struct, map and union types, macros,
  transactions with snapshot isolation, and the usual DDL and DML with `RETURNING`.
- **Files:** read and write Parquet, CSV and JSON, query them in place (`SELECT * FROM 'data/*.parquet'`),
  and read Excel files. Remote files over HTTP(S), S3, Google Cloud Storage and Azure Blob Storage.
- **Storage:** a single-file database with a write-ahead log, checkpoints and compression (RLE, bit-packing,
  dictionaries, FSST and more), or an in-memory database.
- **Interfaces:** the `pintail` shell, a notebook in the browser, Rust, Python, a C API, and a server that
  speaks the Postgres wire protocol and Arrow Flight SQL.
- **Benchmarks built in:** TPC-H and TPC-DS data generators, queries and answers
  (`CALL dbgen(sf = 1)`, `CALL dsdgen(sf = 1)`, `tpch_queries()`, ...).

## Status

Version 1.0.0. 5,666 of the 6,090 files of the SQL test suite that run pass (**93.0%**); the numbers per
directory are in [`docs/STATUS.md`](docs/STATUS.md). What is left is in
[`docs/REMAINING_WORK.md`](docs/REMAINING_WORK.md), and what changed in [`CHANGELOG.md`](CHANGELOG.md).

## Install

Build from source with Rust 1.95 or later (`rust-toolchain.toml` selects it):

```bash
cargo build --release -p pintail-cli
```

The shell is then `target/release/pintail`. For Python:

```bash
pip install pintaildb
```

## Quick start

### Shell

```bash
target/release/pintail my.db "CREATE TABLE t AS SELECT range AS i FROM range(10); SELECT sum(i) FROM t"
target/release/pintail                  # an in-memory database, interactively
```

### Notebook

`pintail notebook` opens a notebook in the browser: SQL in cells, results as tables, charts and query
plans, saved to `.pnb` files ([`docs/NOTEBOOK.md`](docs/NOTEBOOK.md)).

```bash
target/release/pintail notebook my.db
```

### Python

A DB API 2.0 connection, with results as Arrow, pandas or Polars, and dataframes you can query by name
([`docs/PYTHON.md`](docs/PYTHON.md)):

```python
import pintail

con = pintail.connect("my.db")
con.execute("SELECT sum(i) FROM range(10) t(i)").fetchone()
```

### Rust

Add the `pintail` crate (by path or git for now):

```rust
let db = pintail::Database::open_in_memory()?;
let mut connection = db.connect()?;
let result = connection.query("SELECT 42 AS answer")?;
assert_eq!(result.value(0, 0), pintail::Value::integer(42));
```

### C

Build `cargo build --release -p pintail-capi`, include `pintaildb.h` and link `-lpintail_capi`:

```c
pintaildb_database db;
pintaildb_connection con;
pintaildb_open(NULL, &db);
pintaildb_connect(db, &con);
pintaildb_result result;
if (pintaildb_query(con, "SELECT 42", &result) == PintailDBSuccess) {
    printf("%lld\n", (long long)pintaildb_value_int64(&result, 0, 0));
}
pintaildb_destroy_result(&result);
pintaildb_disconnect(&con);
pintaildb_close(&db);
```

### Server

`pintail-server` serves databases to many clients over the Postgres wire protocol and Arrow Flight SQL
([`docs/PINTAIL_SERVER_DESIGN.md`](docs/PINTAIL_SERVER_DESIGN.md)).

## Repository layout

```
crates/
├── pintail/            # the public Rust API
├── pintail-common/     # types, vectors, data chunks, values
├── pintail-parser/     # the SQL parser: PEG grammar engine, AST, transformer
├── pintail-core/       # catalog, functions, binder, planner, optimizer, execution, storage
├── pintail-main/       # Database, Connection, ClientContext, settings, EXPLAIN
├── pintail-cli/        # the pintail shell
├── pintail-notebook/   # the notebook (server and Svelte web app)
├── pintail-server/     # the network server (Postgres wire protocol, Flight SQL)
├── pintail-capi/       # the C API, built as libpintail_capi
├── pintail-python/     # the Python package (PyO3, maturin)
├── pintail-httpfs/     # HTTP(S), S3 and Google Cloud Storage file systems
├── pintail-azure/      # Azure Blob Storage and ADLS Gen2
├── pintail-aws/        # the credential_chain secret provider
├── pintail-encodings/  # CSV encodings beyond UTF-8, Latin-1 and UTF-16
├── pintail-excel/      # read_xlsx
├── pintail-tpch/       # TPC-H generator, queries and answers
└── pintail-tpcds/      # TPC-DS generator, queries and answers
tools/sqllogictest/     # the SQL test runner and known_passing.txt
docs/                   # architecture, porting guide, design notes, status
```

The main crates have a README each:
[`pintail-common`](crates/pintail-common/README.md),
[`pintail-parser`](crates/pintail-parser/README.md),
[`pintail-core`](crates/pintail-core/README.md),
[`pintail-main`](crates/pintail-main/README.md),
[`pintail`](crates/pintail/README.md),
[`pintail-cli`](crates/pintail-cli/README.md),
[`pintail-notebook`](crates/pintail-notebook/README.md) and
[`pintail-python`](crates/pintail-python/README.md).
[`docs/ARCHITECTURE.md`](docs/ARCHITECTURE.md) explains how a query flows through them.

## Development

```bash
cargo fmt --all
cargo clippy --workspace --all-targets -- -D warnings    # the CI gate
cargo test --workspace
```

### The SQL test suite

`tools/sqllogictest` runs the upstream `.test` files against PintailDB. It expects the upstream source
checkout at `../cpp-baseline` (or pass `--baseline-root`), at the commit recorded as `CPP_BASELINE` in
[`.github/workflows/ci.yml`](.github/workflows/ci.yml) (see [`docs/UPSTREAM_SYNC.md`](docs/UPSTREAM_SYNC.md)).

```bash
cargo build --release -p sqllogictest
./target/release/sqllogictest --allow-failures --isolate --timeout 60    # the whole suite
./target/release/sqllogictest test/sql/select -v                         # one directory, verbose
```

Useful flags: `-j N`, `--slow` (include `.test_slow` files), `--isolate` with `--timeout` (each file in its own
process, so a crash or hang fails only that file), `--known-passing` / `--passing-out` (the regression gate CI
uses), `--status-out docs/STATUS.md`, and `--engine reference` (with `--features reference`, to run the same
files against the C++ engine).

## License

MIT ([`LICENSE`](LICENSE)). The copyright and licence notice of the C++ code PintailDB was ported from is in
[`third_party/cpp-baseline/LICENSE`](third_party/cpp-baseline/LICENSE). The TPC-H and TPC-DS generators come
under the TPC's licenses.
