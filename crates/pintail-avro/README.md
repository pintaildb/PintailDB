# pintail-avro

Apache Avro files for PintailDB. It adds the table functions `read_avro`, `read_single_avro_file` and
`avro_metadata`, lets a query name an `.avro` file directly (`FROM 'events.avro'`), and adds `COPY ... TO` with
`FORMAT avro` (options `CODEC`, `ROOT_NAME`, `FIELD_IDS`, `METADATA`, `SANITIZE_FIELD_NAMES`). It reads and
writes the Avro object container format itself, with the null, deflate, snappy, zstandard and bzip2 codecs, and
decodes values straight into typed vectors. `pintail-main` registers it on every new database when built with
the `avro` feature; from Rust, `AvroReader` reads the chunks of one file.

## Files

| File | What it does |
|---|---|
| `src/lib.rs` | `register`: adds the table functions, the `.avro` replacement scan (`replacement_scan`) and the copy function (`copy_function`); `read_avro_function` builds the `read_avro` set |
| `src/container.rs` | the object container file: `MAGIC`, the header (`header`, metadata, sync marker), `Block` / `BlockInfo` / `AvroFile` for reading blocks, `Codec` for compressing and decompressing them, and the varint writers `write_long` / `write_bytes` |
| `src/schema.rs` | `Schema`, `Field`, `Logical`: the Avro schema parsed from the JSON a file stores under `avro.schema`, including field ids and the map-as-array form |
| `src/types.rs` | `transform_schema`, `transform_column`, `Node`, `AvroColumn`: the SQL type each schema node is read as |
| `src/decode.rs` | `ColumnDecoder`, `create_decoder`, `Cursor`: one decoder per column that reads values from a block's bytes into typed buffers, without building a `Value` per row |
| `src/read.rs` | `AvroReader` (the chunks of one file), and the table functions `ReadAvro` (`read_avro`, with `filename`, `file_row_number`, `union_by_name`, `hive_partitioning`, `schema`, ...), `ReadSingleAvroFile` and `AvroMetadata` |
| `src/write.rs` | `WriteAvro`, `WriteAvroBound`: `COPY ... TO ... (FORMAT avro)`, the schema of the rows and one block per chunk |
