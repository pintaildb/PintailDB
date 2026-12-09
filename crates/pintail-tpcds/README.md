# pintail-tpcds

`pintail-tpcds` is the TPC-DS benchmark for PintailDB: dsdgen, the TPC-DS data generator, in pure Rust, with the
schema of its 24 tables, the 99 queries and their expected answers at scale factors 0.01 and 1. It gives the schema
as data and the rows as `DataChunk`s, and has no SQL side of its own. `pintail-core` and `pintail-main` build on it to
give SQL users `CALL dsdgen(sf = ...)`, `SELECT * FROM dsdgen(...)`, `PRAGMA tpcds(n)`, `tpcds_queries()` and
`tpcds_answers()`.

## Files

| File | What it does |
|---|---|
| `src/lib.rs` | `Table` (the 24 tables: `ALL`, `info`, `name`, `types`, `child`), `ColumnType`, `TableInfo`, `TableDefinition`, `tpcds_schema(suffix, keys)` and the re-exports |
| `src/dsdgen_schema.rs` | generated, do not edit: `TABLES`, the columns, types and primary keys of the 24 tables |
| `src/dsdgen.rs` | `dsdgen(sf)` and `DsdGen`, an iterator of `(Table, DataChunk)` over every table in order |
| `src/append_info.rs` | `AppendInfo`: collects the values the table builders append, column by column, into chunks of at most 2048 rows |
| `src/queries.rs` | `QUERIES_COUNT`, `query`, `query_for_scale` (scales query 9's thresholds), `answer`, `TPCDS_ANSWERS_SCALE_FACTORS` |
| `src/dsdgen_c/mod.rs` | `Ctx`: all of the generator's state (parameters, table definitions, random streams, distributions, per-table `State`) |
| `src/dsdgen_c/w_*.rs` | the 24 table builders, one per table (`w_store_sales.rs`, `w_item.rs`, ...); each sales builder also makes its returns rows |
| `src/dsdgen_c/address.rs` | `DsAddr`, `city_hash`: street addresses |
| `src/dsdgen_c/build_support.rs` | `HierarchyState`, `mk_bkey`: item hierarchies, syllable words and business keys shared by the builders |
| `src/dsdgen_c/columns.rs` | the column and random stream numbers of every table |
| `src/dsdgen_c/constants.rs` | the generator's constants |
| `src/dsdgen_c/date.rs` | `DateT`, `jtodt`, `dttoj`: calendar dates and Julian day numbers |
| `src/dsdgen_c/decimal.rs` | `Decimal`, `itodec`, `strtodec`, `decimal_t_op`: fixed-point decimals |
| `src/dsdgen_c/dist.rs` | `Dist`, `find_dist`: the distributions of `tpcds.idx` and weighted picks from them |
| `src/dsdgen_c/genrand.rs` | `Rng`, `initial_streams`: a Lehmer random stream per column, which can be skipped ahead |
| `src/dsdgen_c/init.rs` | the "already initialized" flags of the generator's functions, cleared in a fresh `Ctx` |
| `src/dsdgen_c/join.rs` | `mk_join`: picks the row of another table a foreign key refers to |
| `src/dsdgen_c/nulls.rs` | `null_set`: decides which columns of a row are NULL |
| `src/dsdgen_c/parallel.rs` | `row_stop`, `split_work`: keeps the random streams in step from row to row and splits a table into parts |
| `src/dsdgen_c/permute.rs` | `get_permutation_entry`: random permutations |
| `src/dsdgen_c/pricing.rs` | `Pricing`, `set_pricing`: prices, discounts, taxes and refunds of a sale or return line |
| `src/dsdgen_c/r_params.rs` | `Params`: the generator's parameters as typed fields with their defaults |
| `src/dsdgen_c/scaling.rs` | `get_rowcount`, `get_id_count`, `date_scaling`: row counts by scale factor and sales per day |
| `src/dsdgen_c/scd.rs` | `change_scd`: slowly changing dimensions, up to three revisions of each business key |
| `src/dsdgen_c/skip_days.rs` | `skip_days`: the sale date of a fact table's first row |
| `src/dsdgen_c/streams.rs` | `STREAMS`: the initial random stream of each column |
| `src/dsdgen_c/tables.rs` | table numbers: the 24 warehouse tables, source tables and pseudo tables |
| `src/dsdgen_c/tdef_data.rs` | `W_TDEFS`, `S_TDEFS`: the definitions of the warehouse and source tables |
| `src/dsdgen_c/tdef_functions.rs` | `builder`: the builder function of each warehouse table |
| `src/dsdgen_c/tdefs.rs` | `Tdef`, `initial_w_tdefs`, `column_tables`: table definitions, flags and lookups |
| `src/dsdgen_c/text.rs` | `gen_text`: random English-like text from the grammar distributions |
| `data/tpcds.idx` | the binary distributions file the generator embeds |
| `data/queries/*.sql` | the 99 queries (`01.sql` ... `99.sql`) with the substitution parameters of SF 1 |
| `data/answers/sf*/*.csv` | the expected results of the 99 queries at SF 0.01 and 1, pipe-separated with a header line |
| `tests/common/mod.rs` | `render_chunk`, `render_all`: render generated chunks as pipe-separated text |
| `tests/generate.rs` | row counts and known rows at SF 0.01, SF 0 and invalid scale factors, chunk shapes and table order, the schema with and without keys |
| `tests/oracle.rs` | compares every generated table byte for byte with a reference dsdgen build at SF 0.01 (ignored by default) |
| `LICENSE-TPC` | the TPC legal notice and disclaimer that cover the TPC-DS generator, distributions, queries and answers in this crate |
