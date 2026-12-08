# pintail-tpcds

`pintail-tpcds` is the TPC-DS benchmark for PintailDB: a pure-Rust port of dsdgen, the TPC-DS data generator, as
the C++ baseline's tpcds extension carries it, with the schema of its 24 tables, the 99 queries, and their expected
answers at scale factors 0.01 and 1. Its output matches the C++ dsdgen byte for byte at SF 0.01. The crate has no
SQL side of its own: it gives the schema as data and the rows as `DataChunk`s. It depends on `pintail-common` alone.
Two crates use it: `pintail-core`, whose binder serves `tpcds_queries()` and `tpcds_answers()` and whose execution
layer runs `dsdgen(...)` in a FROM clause, and [`pintail-main`](../pintail-main/README.md), which runs
`CALL dsdgen(...)` and `PRAGMA tpcds(n)` (its `tpc` module).

The generator, distributions, queries and answers are TPC material, under the TPC's terms in
[`LICENSE-TPC`](LICENSE-TPC) (a legal notice that the TPC reserves all rights in the Work, with a disclaimer of
warranty and liability). `Cargo.toml` packages that file with the crate.

## At a glance

| | |
|---|---|
| Lines of Rust | 9,851 (`find src -name '*.rs' \| xargs cat \| wc -l`), of which 8,196 are the generator in `src/dsdgen_c/` |
| Entry points | `dsdgen(sf) -> Result<DsdGen>` (an iterator of `(Table, DataChunk)`), `Table`, `tpcds_schema(suffix, keys)`, `query`, `query_for_scale`, `answer` |
| C++ it ports | `cpp-baseline/extension/tpcds/`: `tpcds_extension.cpp`, `dsdgen/dsdgen.cpp`, `dsdgen_helpers.cpp`, `append_info-c.cpp`, `include/dsdgen_schema.hpp`, and the C generator in `dsdgen/dsdgen-c/`, file by file |

## Using it

```sql
-- create the 24 tables and fill them at scale factor 1
CALL dsdgen(sf = 1);
-- with primary keys, replacing tables that are there, into another schema with a suffix
CALL dsdgen(sf = 0.01, keys = true, overwrite = true, schema = 'ds', suffix = '_test');
-- in a FROM clause: the scan gives no rows, and its run creates and fills the tables
SELECT * FROM dsdgen(sf = 0.01);

-- run query 1; query 9 changes with the scale factor
PRAGMA tpcds(1);
PRAGMA tpcds(9, sf = 10);

-- the queries and the stored answers
SELECT query FROM tpcds_queries() WHERE query_nr = 72;
SELECT * FROM tpcds_queries(sf = 10);
SELECT answer FROM tpcds_answers() WHERE query_nr = 1 AND scale_factor = 1;
```

`dsdgen` takes the named parameters `sf` (DOUBLE, default 0, which creates the tables and leaves them empty),
`catalog`, `schema`, `suffix`, `overwrite` (`CREATE OR REPLACE TABLE`; without it an existing table is an error) and
`keys` (a primary key on each table). A NaN scale factor or one above 100000 is an error. In a FROM clause the
`catalog` option is not supported. `tpcds_queries` returns `(query_nr INTEGER, query VARCHAR)`, with an optional
scale factor (positional or `sf`). `tpcds_answers` returns `(query_nr INTEGER, scale_factor DOUBLE, answer VARCHAR)`
for the scale factors the C++ lists, 1 and 10; as in the C++, there are no answers for 10, so a scan that reaches
them fails.

## Layout

| File | What it holds | Ported from |
|---|---|---|
| [`src/lib.rs`](src/lib.rs) | `ColumnType`, `TableInfo`, `Table` (the 24 tables, `ALL`, `info`, `name`, `types`, `child`), `TableDefinition`, `tpcds_schema`, the re-exports | `tpcds_extension.cpp`, `DSDGenWrapper::CreateTPCDSSchema` |
| [`src/dsdgen_schema.rs`](src/dsdgen_schema.rs) | `TABLES`: the columns, types and primary keys of the 24 tables; generated from the C++ header, do not edit | `include/dsdgen_schema.hpp` |
| [`src/dsdgen.rs`](src/dsdgen.rs) | `dsdgen` and `DsdGen`, which walks the tables and their rows | `dsdgen.cpp`, `dsdgen_helpers.cpp` |
| [`src/append_info.rs`](src/append_info.rs) | `AppendInfo`: collects the values the table builders append, column by column in typed buffers, into chunks of at most 2048 rows | `append_info-c.cpp` |
| [`src/queries.rs`](src/queries.rs) | `QUERIES_COUNT`, `query`, `query_for_scale` (query 9's thresholds), `answer`, `TPCDS_ANSWERS_SCALE_FACTORS` | `DSDGenWrapper::GetQuery` / `GetAnswer` |
| [`src/dsdgen_c/`](src/dsdgen_c/mod.rs) | the generator: `mod.rs` (`Ctx`, all the C code's global state), 24 table builders `w_*.rs` (a sales builder also makes its returns rows), and the support modules: random streams (`genrand`, `streams`, `parallel`, `skip_days`), distributions (`dist`), table definitions (`tdefs`, `tdef_data`, `tdef_functions`, `tables`, `columns`), row counts (`scaling`), slowly changing dimensions (`scd`), foreign keys (`join`), NULLs (`nulls`), prices (`pricing`), dates, decimals, addresses, text, permutations, parameters | `dsdgen/dsdgen-c/*.cpp` and headers |
| [`data/tpcds.idx`](data/tpcds.idx) | the binary distributions file, with the bytes of the C++ `include/tpcds_idx.hpp` (which differs from `dsdgen/tpcds.idx` in 9 bytes) | `tpcds_idx.hpp` |
| [`data/queries/`](data/queries) | `01.sql` ... `99.sql`, the 99 queries with the substitution parameters of SF 1 | `dsdgen/queries/` |
| [`data/answers/`](data/answers) | `sf0.01/` and `sf1/`, each with `01.csv` ... `99.csv`: the expected results, pipe-separated with a header line | `dsdgen/answers/` |
| [`tests/`](tests) | `generate.rs`, `oracle.rs`, and `common/` (renders the generated chunks as pipe-separated text, as the C++ driver writes it) | |

## Key types and APIs

- **`Table`**: the 24 tables, numbered as in dsdgen; `Table::ALL` is the order the C++ creates them in.
  `info() -> &TableInfo` (name, columns with `ColumnType`, primary key), `name()`, `types()`, `from_name()`,
  `child()` (the returns table a sales table generates) and `is_child()`.
- **`ColumnType`**: `Integer`, `BigInt`, `Varchar`, `Date`, `Decimal(width, scale)`; `logical_type()`.
- **`tpcds_schema(suffix, keys) -> Vec<TableDefinition>`**: the `CREATE TABLE` the C++ runs, as data: name with the
  suffix, columns and their `LogicalType`s, and the primary key when `keys` is set. The caller applies `overwrite`.
- **`dsdgen(sf) -> Result<DsdGen>`**: `DsdGen` is an `Iterator<Item = (Table, DataChunk)>`.
- **`query(n)`**, **`query_for_scale(n, sf)`**, **`answer(sf, n)`**, `QUERIES_COUNT` (99),
  `TPCDS_ANSWERS_SCALE_FACTORS` (`[1.0, 10.0]`).

## How it works

`dsdgen(sf)` checks the scale factor and builds a fresh `Ctx`: the parameters, the table definitions, the random
streams (one Lehmer generator per column) and the distributions, loaded from the embedded `tpcds.idx`. The C code
keeps this state in globals and function statics; here it all lives in `Ctx`, which every ported function takes,
so generators are independent and can run on any thread. Each `w_*` module keeps its table's row and statics in a
`State` on the context.

`DsdGen::next` goes through the tables in table-number order. For each it calls the table's builder once per row;
the builder appends the row's values to `AppendInfo`, which hands back a chunk when 2048 rows are full. A sales
table's builder also makes the rows of its returns table, so the chunks of the two are interleaved, each table's
chunks still in row order. A scale factor of 0 or less yields no rows. The caller creates the tables and appends the
chunks: `pintail-main` batches 60 chunks of a table into one INSERT.

`query_for_scale` returns the stored query unchanged except for query 9, whose five thresholds (drawn by qgen from
a range proportional to the scale factor) are scaled from their SF 1 values.

## Status and gaps

- The C++ parallel generation is not ported: one generator produces all tables in order. `dsdgen` takes no
  `children` or `step`.
- `dsdgen(...)` in a FROM clause does not take `catalog`.
- Answers exist for SF 0.01 and 1 only; `tpcds_answers()` fails when its scan reaches SF 10, as the C++ does.
- Item 19 of [`docs/REMAINING_WORK.md`](../../docs/REMAINING_WORK.md) tracks TPC-DS correctness (99/99 at SF 0.01)
  and the generators.

## Testing

- [`tests/generate.rs`](tests/generate.rs): at SF 0.01, the row count of every table and known rows; SF 0 and below
  generate nothing, NaN and SF above 100000 fail; chunks are full except at a table's end and tables come in order
  (a returns table only next to its sales table); the schema with and without keys and a suffix.
- [`tests/oracle.rs`](tests/oracle.rs) (ignored by default): builds the C++ dsdgen from a C++ baseline checkout with
  `third_party/cpp-baseline/tpcds/build_dsdgen.sh` and compares every table byte for byte. It needs a C++
  compiler. `PINTAILDB_CHECKOUT` points at the checkout (default `../cpp-baseline` next to the workspace), and
  `TPCDS_ORACLE_SF` picks a scale factor other than 0.01.
- Unit tests (5): queries and answers (`src/queries.rs`), decimal parsing, address hashes, Julian dates and the
  loading of the distributions (`src/dsdgen_c/`).
- From SQL, the C++ baseline's `test/sql/tpcds/` files `dsdgen_readonly.test`, `dsdgen_sync_scan.test`,
  `tpcds_queries_sf.test` and `tpcds_sf0.test` are in the sqllogictest gate
  ([`tools/sqllogictest/known_passing.txt`](../../tools/sqllogictest/known_passing.txt)), and
  [`../pintail/tests/tpc_generate.rs`](../pintail/tests/tpc_generate.rs) covers `dsdgen(...)` in a FROM clause.

```sh
cargo test -p pintail-tpcds
PINTAILDB_CHECKOUT=/path/to/cpp-baseline cargo test --release -p pintail-tpcds --test oracle -- --ignored --nocapture
```
