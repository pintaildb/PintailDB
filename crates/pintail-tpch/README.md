# pintail-tpch

`pintail-tpch` is the TPC-H benchmark for PintailDB: a pure-Rust port of dbgen, the TPC-H data generator, as the
C++ baseline's tpch extension carries it, together with the 22 queries and their expected answers at scale
factors 0.01, 0.1 and 1. The generator writes exactly the rows the C++ baseline's `CALL dbgen(sf = ...)` writes;
the crate only generates data and has no SQL side of its own. It depends on `pintail-common` alone (`DataChunk`,
`LogicalType`, `Date`, errors). Two crates use it: `pintail-core`, whose binder serves `tpch_queries()` and
`tpch_answers()` and whose execution layer runs `dbgen(...)` in a FROM clause, and
[`pintail-main`](../pintail-main/README.md), which runs `CALL dbgen(...)` and `PRAGMA tpch(n)` (its `tpc` module).

The TPC code is owned by the Transaction Processing Performance Council and used under the TPC end user license
agreement in [`LICENSE`](LICENSE) (version 2.2); `Cargo.toml` names that file as the crate's licence
(`license-file`), and each ported file carries a TPC copyright line.

## At a glance

| | |
|---|---|
| Lines of Rust | 3,924 (`find src -name '*.rs' \| xargs cat \| wc -l`), of which 1,194 are the generated `src/text_pool_checkpoints.rs` |
| Entry points | `DBGenGenerator::{new, next_chunk, progress, is_finished}`, `TpchTable`, `tpch_schema`, `validate_tpch_table_schema`, `get_query`, `get_query_for_sf`, `get_answer` |
| C++ it ports | `cpp-baseline/extension/tpch/`: `tpch_extension.cpp` and `dbgen/` (`dbgen.cpp`, `bm_utils.cpp`, `build.cpp`, `dbgen_gunk.cpp`, `permute.cpp`, `rnd.cpp`, `rng64.cpp`, `speed_seed.cpp`, `text.cpp`, and the headers `dss.h`, `tpch_constants.hpp`, `text_pool_checkpoints.h`) |

## Using it

```sql
-- create the 8 tables (if they are not there) and fill them at scale factor 1
CALL dbgen(sf = 1);
-- into another schema or attached database, with a suffix on the table names
CALL dbgen(sf = 0.1, schema = 'tpch', suffix = '_small');
CALL dbgen(sf = 0.1, catalog = 'other');
-- one part of a load split in 10: children and step go together
CALL dbgen(sf = 10, children = 10, step = 0);
-- in a FROM clause: the scan gives no rows, and its run creates and fills the tables
SELECT * FROM dbgen(sf = 0.01);

-- run query 1; Q11 changes with the scale factor
PRAGMA tpch(1);
PRAGMA tpch(11, sf = 10);

-- the queries and the stored answers
SELECT query FROM tpch_queries() WHERE query_nr = 6;
SELECT * FROM tpch_queries(sf = 10);
SELECT answer FROM tpch_answers() WHERE query_nr = 1 AND scale_factor = 0.01;
```

`dbgen` takes the named parameters `sf` (DOUBLE, default 0, which creates the tables and leaves them empty),
`catalog`, `schema`, `suffix`, `overwrite`, `children` and `step` (UINTEGER). The tables are created with
`CREATE TABLE IF NOT EXISTS`, every column NOT NULL; a table that was already there must have the columns dbgen
fills, or the call fails. A NaN scale factor or one above 100000 is an error, and so is `children` without `step`.
In a FROM clause the `catalog` option is not supported (`CALL dbgen(...)` takes it). `tpch_queries` returns
`(query_nr INTEGER, query VARCHAR)`; its scale factor is a positional argument or `sf`. `tpch_answers` returns
`(query_nr INTEGER, scale_factor DOUBLE, answer VARCHAR)`, each answer as pipe-separated text with a header line.

## Layout

| File | What it holds | Ported from |
|---|---|---|
| [`src/lib.rs`](src/lib.rs) | the public API (re-exports) and its documentation | `tpch_extension.cpp`, `tpch_extension.hpp`, `dbgen.hpp` |
| [`src/dbgen.rs`](src/dbgen.rs) | `TpchTable` and the schema, `validate_tpch_table_schema`, the row generators that write straight into chunks, `DBGenGenerator`, the queries and answers | `dbgen/dbgen.cpp` |
| [`src/constants.rs`](src/constants.rs) | `TPCH_QUERIES_COUNT`, the queries and the answers, included from `data/` | `include/tpch_constants.hpp` |
| [`src/dss.rs`](src/dss.rs) | the generator's definitions, table and seed constants, `DBGenContext` | `dss.h`, `shared.h`, `config.h` |
| [`src/bm_utils.rs`](src/bm_utils.rs) | distributions (`Distribution`, `pick_distribution`), dates; embeds `data/dists.dss` | `bm_utils.cpp` |
| [`src/dbgen_gunk.rs`](src/dbgen_gunk.rs) | `load_dists`: the distributions, loaded once and shared | `dbgen_gunk.cpp` |
| [`src/text.rs`](src/text.rs) | `TextPool`, the 300 MiB pool of pseudo-text that comments are cut from | `text.cpp` |
| [`src/text_pool_checkpoints.rs`](src/text_pool_checkpoints.rs) | the checkpoint (sentence offset and RNG state) each pool chunk starts from; generated, do not edit | `text_pool_checkpoints.h` |
| [`src/rnd.rs`](src/rnd.rs), [`src/rng64.rs`](src/rng64.rs) | the random number streams (32-bit and 64-bit) | `rnd.cpp`, `rng64.cpp` |
| [`src/speed_seed.rs`](src/speed_seed.rs) | skipping the streams ahead, so a step starts where the rows before it left the seeds | `speed_seed.cpp` |
| [`src/build.rs`](src/build.rs), [`src/permute.rs`](src/permute.rs) | `mk_sparse` (sparse order keys) and `permute_dist` | `build.cpp`, `permute.cpp` |
| [`data/dists.dss`](data/dists.dss) | the distributions dbgen draws from, as plain text | `dists_dss.h` |
| [`data/queries/`](data/queries) | `q01.sql` ... `q22.sql`, the 22 queries with the substitution parameters of SF 1 | `dbgen/queries/` |
| [`data/answers/`](data/answers) | `sf0.01/`, `sf0.1/`, `sf1/`, each with `q01.csv` ... `q22.csv`: the expected results, pipe-separated with a header | `dbgen/answers/` |
| [`examples/dbgen_tbl.rs`](examples/dbgen_tbl.rs) | writes the tables of a scale factor as `.tbl` files and prints the time spent | |
| [`tests/`](tests) | `generator.rs`, `oracle.rs`, and `common/` (`tbl.rs` renders chunks as `.tbl` text) | |

## Key types and APIs

- **`TpchTable`**: the 8 tables. `TpchTable::ALL` is the order the C++ creates them in (region, nation, supplier,
  customer, part, partsupp, orders, lineitem); `name()`, `column_names()`, `types()` and `schema()` describe each.
- **`tpch_schema() -> Vec<TpchTableSchema>`**: every table's name and columns (`TpchColumn`: name, type,
  `not_null`).
- **`validate_tpch_table_schema(table, table_name, &[(name, &type)]) -> Result<()>`**: the check of an existing
  table, with the C++ error messages (`ValidateTPCHTableSchema`).
- **`DBGenGenerator::new(sf, children, step) -> Result<DBGenGenerator>`** (also `create_dbgen_generator`), then
  `next_chunk() -> Option<(TpchTable, DataChunk)>` (it is also an `Iterator`), `progress()` in `[0, 100]` and
  `is_finished()`. Chunks hold at most 2048 rows with the table's types: DECIMAL(15, 2) as unscaled `i64`, DATE as
  `Date`, VARCHAR in the chunk's own string buffer.
- **`get_query(n)`**, **`get_query_for_sf(n, sf)`** (only Q11's FRACTION, `0.0001 / sf`, changes),
  **`get_answer(sf, n)`** for the scale factors in `TPCH_ANSWER_SCALE_FACTORS`, and `TPCH_QUERIES_COUNT` (22).

## How it works

`DBGenGenerator::new` checks the arguments, loads the distributions and the text pool, and plans the work: each
table's rows, or with `children` and `step` the slice of them that step covers, its seeds skipped ahead with
`speed_seed`. `next_chunk` then runs the row generators of `dbgen.rs`, which append each row's columns straight
into typed chunk buffers, and yields full chunks tagged with their table, in the order the C++ appends them in its
sequential mode (orders and lineitem, and part and partsupp, are generated together). The caller creates the
tables and appends the chunks: `pintail-main` batches 60 chunks of a table into one INSERT.

Comments are random slices of the text pool. Every pool chunk starts from a precomputed checkpoint, so chunks are
independent, and the whole pool is generated once, on all cores, when it is first made.

Differences from the C++, which appends into catalog tables: the generator yields chunks rather than appending
them; strings are copied into the chunks rather than referenced in the pool; progress counts rows as they are
generated rather than per batch of 100000. Routines the C++ generator does not call (the `mk_*` row builders,
`AdvanceRand64`, the parse-based text routines, ...) are not ported.

## Status and gaps

- The C++ parallel generation mode is not ported: one generator produces the rows sequentially. Its parallel mode
  generates the same rows per table, only cut into chunks differently.
- `dbgen(...)` in a FROM clause does not take `catalog`.
- Answers exist for SF 0.01, 0.1 and 1 only; `get_answer` fails for other scale factors.
- Item 19 of [`docs/REMAINING_WORK.md`](../../docs/REMAINING_WORK.md) tracks TPC-H correctness and the generators;
  item 48 is the performance gate on TPC-H SF10.

## Testing

- [`tests/generator.rs`](tests/generator.rs): row counts and known first and last rows of each table at SF 0.01,
  chunk sizes and types, progress that only grows, a load split into steps that adds up to the whole, SF 0 that
  generates nothing, the argument errors, the schema and its validation errors, the queries (including Q11 at
  other scale factors) and the answers.
- [`tests/oracle.rs`](tests/oracle.rs) (ignored by default): builds the C++ dbgen from a C++ baseline checkout with
  `third_party/cpp-baseline/tpch/build_dbgen.sh` and compares every table, rendered as `.tbl` files, byte for byte
  at SF 0.01 and 0.1. It needs a C++ compiler; point `CPP_BASELINE_SOURCE` at the checkout.
- Unit tests: `mk_sparse` keys (`src/build.rs`) and skipping ahead against stepping (`src/speed_seed.rs`).
- From SQL, the C++ baseline's `test/sql/tpch/` files `dbgen_readonly.test`, `dbgen_reference_values.test`,
  `tpch_queries_sf.test` and `tpch_sf0.test` are in the sqllogictest gate
  ([`tools/sqllogictest/known_passing.txt`](../../tools/sqllogictest/known_passing.txt)), and
  [`../pintail/tests/tpc_generate.rs`](../pintail/tests/tpc_generate.rs) covers `dbgen(...)` in a FROM clause.

```sh
cargo test -p pintail-tpch
CPP_BASELINE_SOURCE=/path/to/cpp-baseline cargo test --release -p pintail-tpch --test oracle -- --ignored
cargo run --release -p pintail-tpch --example dbgen_tbl -- 0.1 /tmp/tpch-sf0.1
```
