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

## Performance

TPC-H, all 22 queries, at scale factors 1 and 10 (1 GB and 10 GB of data), against DuckDB 2.0.1 on the same
database files. Times are CPU milliseconds on one thread (`SET threads = 1`), the best of five runs after a
warm-up, on an Apple M1 Pro (8 cores, 16 GB). Speed above 1 means PintailDB is faster.

| Query | SF1 PintailDB | SF1 DuckDB 2.0.1 | SF1 speed | SF10 PintailDB | SF10 DuckDB 2.0.1 | SF10 speed |
|---|--:|--:|--:|--:|--:|--:|
| Q1 | 104 | 81 | 0.77× | 946 | 902 | 0.95× |
| Q2 | 9 | 7 | 0.79× | 45 | 41 | 0.90× |
| Q3 | 41 | 35 | 0.85× | 411 | 463 | 1.13× |
| Q4 | 28 | 29 | 1.01× | 410 | 357 | 0.87× |
| Q5 | 44 | 37 | 0.85× | 456 | 419 | 0.92× |
| Q6 | 13 | 18 | 1.37× | 135 | 179 | 1.32× |
| Q7 | 46 | 37 | 0.80× | 529 | 431 | 0.81× |
| Q8 | 35 | 36 | 1.03× | 337 | 388 | 1.15× |
| Q9 | 129 | 126 | 0.98× | 1,878 | 1,866 | 0.99× |
| Q10 | 97 | 70 | 0.72× | 1,029 | 760 | 0.74× |
| Q11 | 8 | 7 | 0.89× | 55 | 56 | 1.02× |
| Q12 | 50 | 38 | 0.76× | 484 | 368 | 0.76× |
| Q13 | 182 | 206 | 1.13× | 2,487 | 2,430 | 0.98× |
| Q14 | 28 | 27 | 0.97× | 339 | 407 | 1.20× |
| Q15 | 17 | 22 | 1.26× | 227 | 249 | 1.10× |
| Q16 | 33 | 24 | 0.73× | 345 | 262 | 0.76× |
| Q17 | 27 | 35 | 1.31× | 313 | 473 | 1.51× |
| Q18 | 88 | 182 | 2.08× | 1,540 | 2,481 | 1.61× |
| Q19 | 26 | 31 | 1.19× | 222 | 321 | 1.45× |
| Q20 | 38 | 42 | 1.11× | 457 | 533 | 1.17× |
| Q21 | 85 | 104 | 1.22× | 1,134 | 1,377 | 1.21× |
| Q22 | 26 | 23 | 0.92× | 313 | 323 | 1.03× |
| **Total** | **1,154** | **1,218** | **1.06×** | **14,090** | **15,086** | **1.07×** |

Overall the two engines are close: PintailDB's total is 5% lower at SF1 and 7% lower at SF10. At SF10 it is
faster on 12 of the 22 queries, most of all on Q18 (1.6×), Q17 (1.5×), Q19 (1.5×) and Q6 (1.3×), and slower on
Q10, Q12 and Q16 (about 0.75×) and Q7 (0.8×). To run the queries yourself: `CALL dbgen(sf = 1)`, then
`PRAGMA tpch(1)` ... `PRAGMA tpch(22)` in the shell, with `.timer on`.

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

## How it works

PintailDB is a library first. The shell, the notebook, the server and the Python and C bindings are thin
clients of the same engine, and they all run it in their own process.

```
 pintail shell   notebook   pintail-server   Python   C API   Rust
        └───────────┴────────────┴───────────┴────────┴───────┘
                                 │
                pintail-main  (databases, connections, settings, transactions)
                                 │
   SQL text ─► pintail-parser ─► pintail-core: bind ─► optimize ─► pipelines on all cores ─► result
                                 │
           storage: one database file, buffer pool, write-ahead log, temporary files
                                 │
    extensions: built in (httpfs, Azure, AWS, Excel, Avro, INET, encodings, TPC-H, TPC-DS),
                or loaded at run time from a .pintail_extension file through the extension ABI
```

A few ideas shape all of it:

- **Columns, in vectors of 2048 values.** Tables are stored by column, and every operator works on a chunk
  of up to 2048 rows at a time with typed, tight loops. A vector can be flat, a single constant, a
  dictionary over another vector or a sequence, so filters and joins often pass rows along without copying
  them.
- **Push-based pipelines on every core.** A query plan is cut into pipelines at every operator that needs
  all its input (a hash table build, an aggregate, a sort). Worker threads claim pieces of a pipeline's
  source and push them through to the end, each into state of its own, merged when the pipeline is done.
- **An optimizer of named passes.** About forty rewrite passes (filter pushdown,
  join ordering by estimated cardinality, statistics propagation, Top-N, late materialization, ...) run in
  a fixed order, each with a name so it can be switched off and timed.
- **One memory budget.** `memory_limit` bounds the cached blocks of database files and the memory of every
  running query together. Sorts, aggregates and joins that outgrow it write to temporary files and finish.
- **Snapshot transactions.** A transaction works on its own copy of the catalog whose tables share their
  data with the database, so readers never block and a rollback is free; conflicting writes are found by
  row id.
- **One file per database.** Row groups of compressed column segments in checksummed blocks, a write-ahead
  log for commits, and checkpoints that never overwrite the blocks the last one uses, so a crash leaves a
  readable file. Scans read only the columns and row groups a query needs.

Each crate's README explains its part in detail:

| Crate | What it is |
|---|---|
| [`pintail-common`](crates/pintail-common/) | vectors, data chunks, types, the row format, sort keys, the file system layer |
| [`pintail-parser`](crates/pintail-parser/) | the SQL grammar and the syntax tree |
| [`pintail-core`](crates/pintail-core/) | the engine: catalog, functions, binder, optimizer, execution, storage |
| [`pintail-main`](crates/pintail-main/) | databases, connections, settings, loading extensions: the client API the others build on |
| [`pintail`](crates/pintail/) | the Rust API |
| [`pintail-cli`](crates/pintail-cli/) | the `pintail` shell |
| [`pintail-notebook`](crates/pintail-notebook/) | the browser notebook |
| [`pintail-server`](crates/pintail-server/) | the Postgres-wire and Flight SQL server |
| [`pintail-python`](crates/pintail-python/) | the Python package |
| [`pintail-capi`](crates/pintail-capi/) | the C API (`pintaildb.h`) |
| [`pintail-httpfs`](crates/pintail-httpfs/), [`pintail-aws`](crates/pintail-aws/), [`pintail-azure`](crates/pintail-azure/) | remote files and their credentials |
| [`pintail-excel`](crates/pintail-excel/), [`pintail-avro`](crates/pintail-avro/), [`pintail-inet`](crates/pintail-inet/), [`pintail-encodings`](crates/pintail-encodings/) | Excel (.xlsx) and Avro files, the INET type, text encodings for CSV |
| [`pintail-tpch`](crates/pintail-tpch/), [`pintail-tpcds`](crates/pintail-tpcds/) | the TPC-H and TPC-DS generators, queries and answers |
| [`pintail-extension`](crates/pintail-extension/), [`pintail-extension-abi`](crates/pintail-extension-abi/), [`pintail-ext-host`](crates/pintail-ext-host/) | the SDK extensions are written with, the binary interface they use, and the loader behind `LOAD` |
| [`tools/sqllogictest`](tools/sqllogictest/) | the SQL test runner and the CI gate |

## Building from source and contributing

The code is a Cargo workspace: one crate per part of the engine and per extension, under [`crates/`](crates/),
each with a README of its own (see the table above).

```bash
cargo clippy --workspace --all-targets -- -D warnings    # the CI gate
cargo test --workspace
```

The SQL test suite runs with [`tools/sqllogictest`](tools/sqllogictest/); its README explains how.

## License

MIT ([`LICENSE`](LICENSE)); third-party notices are in
[`third_party/cpp-baseline/LICENSE`](third_party/cpp-baseline/LICENSE). The TPC-H and TPC-DS generators come
under the TPC's licenses.
