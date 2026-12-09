# Changelog

## 0.1.0

The first release of PintailDB, a port of the C++ baseline to Rust. It follows the C++ baseline commit `d4eea3f208d`
(see [`docs/UPSTREAM_SYNC.md`](docs/UPSTREAM_SYNC.md)) and is measured against that commit's test
suite.

### Name

- The project is PintailDB. While it was being ported it was called duckrs; the crates are now
  `pintaildb-*`, the shell is `pintaildb` and the C library is `libpintaildb_capi`. The C API keeps
  The C++ baseline's `pintaildb_*` functions and `pintaildb.h`.

### SQL

- 5,666 of the 6,090 test files that run pass (**93.0%**; 6,367 in all, 277 skipped), against the C++ baseline's test suite at commit `d4eea3f208d`. The v1 target was 90%. The phase gates are met: `test/parquet` at 87.4% of its files (gate 80%), `test/sql/cte` at 84.5%.
- The C++ baseline's PEG parser runs the C++ baseline's own grammar: 99.99% of the statements the corpus expects to
  parse are accepted, and every one that parses also transforms and renders back like the C++ baseline's
  `ToString`.
- The binder, the logical planner, the C++ baseline's optimizer rules (filter pushdown, join order,
  statistics propagation, common subplans, CTE inlining, ...) and a vectorized executor with
  hash joins, hash aggregation (with a perfect hash for small integer groups), window functions,
  sorting and out-of-core spilling to the temporary directory.
- The C++ baseline's database file format and write-ahead log: files written by the C++ baseline can be read, and
  checkpoints, compression (including ZSTD, ALP, Roaring and dictionary) and recovery follow C++.
  Corrupt files are reported as C++ reports them. A database file open for writing is locked, so
  another process can't open it at the same time ("Could not set lock on file"), as in the C++ baseline.
- Parquet, CSV (with the C++ baseline's sniffer) and JSON reading and writing.
- TPC-H and TPC-DS: `dbgen` / `dsdgen` (as `CALL` and in a FROM clause), `PRAGMA tpch(n)` /
  `PRAGMA tpcds(n)`, and their queries and answers. TPC-H at scale factor 10 ran at 0.58× of
  C++ baseline's time in the last measurement.

### Interfaces

- The `pintaildb` shell, ported from the C++ baseline's CLI (dot commands, output modes, highlighting).
- `pintaildb notebook`: a notebook in the browser, served on this machine. SQL and Markdown cells,
  results that scroll through millions of rows, charts, plans, export to CSV, Parquet or JSON
  lines, and notebooks saved as `.pnb` files. See [`docs/NOTEBOOK.md`](docs/NOTEBOOK.md).
- The Rust API (`pintaildb::Database`, `Connection`, prepared statements, appenders, user-defined
  scalar, aggregate and table functions, replacement scans).
- The C++ baseline's C API (`pintaildb.h`, v1): all 548 functions, including prepared statements, appenders
  (also over a query), data chunks and vectors, Arrow, user-defined functions, casts, types, copy
  functions, config options, profiling, logging, the instance cache, the catalog and threading.
  167 of the 179 test cases of the C++ baseline's C API tests pass.

### Not in 0.1.0

- Extensions (`LOAD`, ICU, httpfs, ...), an event-driven executor and streaming CTEs, and the
  C API v2. See [`docs/REMAINING_WORK.md`](docs/REMAINING_WORK.md).
