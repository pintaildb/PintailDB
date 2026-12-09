# pintail-tpch

`pintail-tpch` is the TPC-H benchmark for PintailDB: dbgen, the TPC-H data generator, in pure Rust, together with
the 22 queries and their expected answers at scale factors 0.01, 0.1 and 1. It produces the rows of the 8 tables as
`DataChunk`s and has no SQL side of its own. `pintail-core` and `pintail-main` build on it to give SQL users
`CALL dbgen(sf = ...)`, `SELECT * FROM dbgen(...)`, `PRAGMA tpch(n)`, `tpch_queries()` and `tpch_answers()`.

## Files

| File | What it does |
|---|---|
| `src/lib.rs` | the public API: re-exports `DBGenGenerator`, `TpchTable`, `tpch_schema`, `get_query`, `get_answer` and the constants |
| `src/dbgen.rs` | `TpchTable`, `tpch_schema`, `validate_tpch_table_schema`, `DBGenGenerator` (`next_chunk`, `progress`, `is_finished`) and the row generators; `get_query`, `get_query_for_sf`, `get_answer` |
| `src/constants.rs` | `TPCH_QUERIES_COUNT`, `TPCH_QUERIES` and the `TPCH_ANSWERS_*` arrays, included from `data/` |
| `src/dss.rs` | `DBGenContext`, `DssHuge` and the generator's table and seed constants |
| `src/bm_utils.rs` | `Distribution`, `pick_distribution`, `read_dist`, `unjulian`: distributions and dates; embeds `data/dists.dss` (`DISTS_DSS`) |
| `src/dbgen_gunk.rs` | `Dists`, `load_dists`: loads the distributions once and shares them |
| `src/text.rs` | `TextPool`: the pool of pseudo-text that comments are cut from, built in parallel from checkpoints |
| `src/text_pool_checkpoints.rs` | generated, do not edit: `TEXT_POOL_CHECKPOINTS`, the sentence offset and random state each pool chunk starts from |
| `src/rnd.rs` | `dss_random`, `unif_int`, `next_rand`, `row_start`, `row_stop_h`: the 32-bit random number streams |
| `src/rng64.rs` | `dss_random64`, `next_rand64`: the 64-bit random number streams |
| `src/speed_seed.rs` | `nth_element` and the `sd_*` functions: skip each table's seeds ahead so a step starts where the rows before it left off |
| `src/build.rs` | `mk_sparse`: sparse order keys |
| `src/permute.rs` | `permute`, `permute_dist`: random permutations of a distribution |
| `data/dists.dss` | the distributions dbgen draws values from, as text |
| `data/queries/*.sql` | the 22 queries (`q01.sql` ... `q22.sql`) with the substitution parameters of SF 1 |
| `data/answers/sf*/*.csv` | the expected results of the 22 queries at SF 0.01, 0.1 and 1, pipe-separated with a header line |
| `examples/dbgen_tbl.rs` | writes the tables of a scale factor as `.tbl` files and prints the time spent |
| `tests/common/mod.rs` | helpers shared by the integration tests |
| `tests/common/tbl.rs` | `write_chunk`: renders chunks as pipe-delimited `.tbl` text |
| `tests/generator.rs` | row counts and known rows at SF 0.01, chunk shapes, progress, steps, argument errors, schema validation, queries and answers |
| `tests/oracle.rs` | compares every generated table byte for byte with a reference dbgen build at SF 0.01 and 0.1 (ignored by default) |
| `LICENSE` | the TPC end user license agreement (version 2.2) that covers the TPC-H generator code, queries and answers in this crate |
