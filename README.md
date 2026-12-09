# PintailDB

PintailDB is an analytical SQL database engine written in Rust. It is a Rust port of
[DuckDB](https://duckdb.org) ([source](https://github.com/duckdb/duckdb)), the in-process analytical database
by DuckDB Labs and its contributors, and keeps DuckDB's SQL dialect, file format and C API; DuckDB's code is
used under its MIT licence. PintailDB is not affiliated with or endorsed by DuckDB Labs or the DuckDB
Foundation.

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

## Documentation

The user manual is at [pintaildb.github.io/pintaildb](https://pintaildb.github.io/pintaildb/): installing, the shell, the notebook, Python,
Rust, C and the server, with tested examples. Its source is [`docs/manual/`](docs/manual/).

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
plans, saved to `.pnb` files ([the manual](https://pintaildb.github.io/pintaildb/interfaces/notebook.html)).

```bash
target/release/pintail notebook my.db
```

### Python

A DB API 2.0 connection, with results as Arrow, pandas or Polars, and dataframes you can query by name
([the manual](https://pintaildb.github.io/pintaildb/interfaces/python.html)):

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

`pintail-server` serves databases to many clients over the Postgres wire protocol (so `psql` and Postgres
drivers can connect) and Arrow Flight SQL. Copy
[`pintail-server.example.toml`](crates/pintail-server/pintail-server.example.toml), set its users and listeners,
and run:

```bash
cargo build --release -p pintail-server
echo 'a password' | target/release/pintail-server hash-password alice   # prints a [[users]] entry for the file
target/release/pintail-server serve --config pintail-server.toml
```

## Using it

Query files where they are, without loading them first:

```sql
SELECT * FROM 'data/events.parquet' LIMIT 10;
SELECT city, count(*) FROM read_csv('data/*.csv') GROUP BY city ORDER BY 2 DESC;
SELECT * FROM 's3://my-bucket/logs/2026/*.parquet' WHERE status >= 500;
```

Keep data in a database file, attach others next to it, and write results back out:

```sql
CREATE TABLE events AS SELECT * FROM 'data/events.parquet';
ATTACH 'archive.db' AS archive;
COPY (SELECT * FROM events WHERE day = DATE '2026-12-01') TO 'day.parquet' (FORMAT parquet);
```

Credentials for remote storage are secrets (`CREATE SECRET (TYPE s3, KEY_ID '...', SECRET '...', REGION '...')`),
and settings are `SET name = value` (`SET memory_limit = '4GB'`, `SET threads = 8`); `SELECT * FROM
pintaildb_settings()` lists them all. In the shell, `.help` lists the dot commands, `.mode` changes how results
are shown, `.timer on` times each statement and `.read file.sql` runs a script.

## Building from source and contributing

The code is a Cargo workspace: one crate per part of the engine and per extension, under [`crates/`](crates/),
each with a README of its own that describes it. [`docs/ARCHITECTURE.md`](docs/ARCHITECTURE.md) explains how a
query flows through them.

```bash
cargo clippy --workspace --all-targets -- -D warnings    # the CI gate
cargo test --workspace
```

The SQL test suite runs with [`tools/sqllogictest`](tools/sqllogictest/); its README explains how.

## License

MIT ([`LICENSE`](LICENSE)); third-party notices are in
[`third_party/cpp-baseline/LICENSE`](third_party/cpp-baseline/LICENSE). The TPC-H and TPC-DS generators come
under the TPC's licenses.
