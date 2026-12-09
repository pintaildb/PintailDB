# pintail-common

The building blocks every other PintailDB crate shares: the type system, scalar values, vectors and data chunks,
the vectorized executors that kernels are written with, the row format of hash tables and sorting, errors,
serialization and the file system layer. It sits at the bottom of the crate graph and depends on no other
PintailDB crate; every other crate uses it.

## Files

| File | What it does |
|---|---|
| `src/lib.rs` | Declares the modules, re-exports `Error`, `ErrorKind` and `Result`, and defines `STANDARD_VECTOR_SIZE` (2048 rows), `SPILL_FILE_PREFIX` and the `prefetch` hint. |
| `src/alloc.rs` | `PintailAllocator`, the process allocator: the system allocator, except that on macOS blocks of `MAPPED_FROM` bytes or more (or of `STORAGE_BLOCK_BYTES`) get their own mapping, returned to the system when freed. |
| `src/column_data.rs` | `ColumnDataCollection`, an append-only chunked columnar buffer that results, CTEs and in-memory tables are materialized into, and `ParallelScanState` for scanning it from several threads. |
| `src/comparison.rs` | The `DuckOrd` total order on stored values (NaN equal to NaN and largest, `-0.0 == 0.0`) and `ComparisonType`, including the NULL-aware `DISTINCT FROM` forms. |
| `src/error.rs` | `Error` with its `ErrorKind` and optional query position, and the `Result` alias. |
| `src/executor.rs` | The typed vector executors: `unary`, `unary_nullable`, `unary_fallible`, `binary`, `binary_fallible`, and the string variants `unary_str`, `unary_str_to_str`, `binary_str`. |
| `src/executor/tests.rs` | Tests of the executors. |
| `src/fmt_float.rs` | `format_with_spec` and `format_hex_float`: the digits printed for a finite FLOAT or DOUBLE, with `FloatSpec` and `FloatFormat`. |
| `src/geojson.rs` | `to_geojson` and `from_geojson`: GeoJSON text of a GEOMETRY and the GEOMETRY of GeoJSON. |
| `src/geometry.rs` | GEOMETRY values as little-endian ISO WKB: `from_wkb`, `from_wkt`, `to_wkt`, `geometry_type`, `GeometryType` and the bounding box `Extent`. |
| `src/geometry_crs.rs` | `Crs`, the coordinate reference system of a `GEOMETRY(crs)` type: parsing, identifying (`try_identify`) and the built-in `default_coordinate_systems`. |
| `src/hash.rs` | Hashing: `murmur64`, `hash_bytes`, `hash_vector` and `combine_hash` over vectors, and the `HashValue` trait. |
| `src/interrupt.rs` | `InterruptHandle` and the per-thread interrupt state and deadline (`max_execution_time`) that pipelines and the binder poll with `check`. |
| `src/json.rs` | `Json`, a parsed JSON value that accepts NaN, Infinity and trailing commas: `parse`, `parse_prefix`, `write`, `pretty`. |
| `src/memory_tag.rs` | `MemoryTag`, what buffer-pool memory is used for, `MemoryInformation` and the `MemoryUsage` trait behind `pintaildb_memory()`. |
| `src/path.rs` | `Path`: a path parsed into scheme, authority, anchor and normalized segments, with `join` and `to_path_string`. |
| `src/render_width.rs` | `render_width`, `char_width` and `next_grapheme_cluster`: display widths and grapheme clusters for the box renderers. |
| `src/serializer.rs` | `BinarySerializer` and its deserializer, the `Serialize`, `Deserialize` and `EnumNames` traits, and `SerializationOptions`, for binary and JSON serialization of plans and storage metadata. |
| `src/serializer/tests.rs` | Tests of the serializer. |
| `src/sort_key.rs` | `OrderModifiers` (`OrderType`, `NullOrder`) and `RowKey`, the byte-comparable sort and group keys of rows, with `RowKeyMap`, `RowKeySet` and `RowKeyBuffer`. |
| `src/sort_key/tests.rs` | Tests of the sort keys. |
| `src/storage_version.rs` | `StorageVersion`: the version of a database file's format, looked up by release name (`from_name`) or serialization number. |
| `src/string_cast.rs` | Text of values: `format_double`, `format_float`, `format_decimal`, `format_blob` and `escape_nested_string`. |
| `src/string_util.rs` | String helpers for error messages: `similarity_score`, `top_n_levenshtein`, `candidates_error_message`, plus `bytes_to_human_readable` and `parse_formatted_bytes`. |
| `src/value.rs` | `Value`, a single typed SQL value with its `ValueData` payload, for constants, the binder and row-at-a-time access. |
| `src/variant.rs` | `VariantNode`, a VARIANT value as a self-contained byte string: building from a `Value`, rendering, `encode` and `decode`. |
| `src/variant/shredding.rs` | VARIANT shredding: `ShreddingStats` picks a common shape, `shred` and `unshred` split values into typed and untyped parts for storage. |

### `src/file_system/`

| File | What it does |
|---|---|
| `src/file_system/mod.rs` | The `FileSystem` and `FileHandle` traits, `OpenFlags`, `FileStats`, `FileOpener` (client settings passed down), `HttpLogger`, `RemoteStats` and secret values. |
| `src/file_system/local.rs` | `LocalFileSystem`: files on the local disk. |
| `src/file_system/virtual_fs.rs` | `VirtualFileSystem`: holds the registered file systems and hands each path to the one that accepts it. |
| `src/file_system/download_cache.rs` | `DownloadCache`: whole files a remote file system downloaded during one query, shared by every handle on that path. |
| `src/file_system/metadata_cache.rs` | `MetadataCache`: size, ETag, last-modified time and object version of remote files, so reopening needs no HEAD request. |

### `src/row/`

| File | What it does |
|---|---|
| `src/row/mod.rs` | The row format: rows of mixed-type values stored contiguously for hash tables, aggregation and sorting; re-exports the types below. |
| `src/row/layout.rs` | `TupleDataLayout`: column offsets, validity bits (`RowValidity`) and aggregate-state slots of a row; `align8`. |
| `src/row/collection.rs` | `TupleDataCollection`, the store of rows, and `RowPtr`, the address of one row. |
| `src/row/matcher.rs` | `RowMatcher`: compares chunk columns against candidate rows to confirm hash-table hits. |
| `src/row/tests.rs` | Tests of the row format. |

### `src/timezone/`

| File | What it does |
|---|---|
| `src/timezone/mod.rs` | `Zone` and the session time zone (`current`, `with_zone`, `find_zone`, `find_calendar`) used for TIMESTAMPTZ once `LOAD icu` has run. |
| `src/timezone/data.rs` | Reads the compressed time zone database into tables the first time a zone is needed. |
| `src/timezone/rules.rs` | The offsets of a zone: its transitions, then its recurring daylight saving rule. |
| `src/timezone/tz_data.zst` | The IANA time zone data, compressed with zstd, embedded in the crate. |

### `src/types/`

| File | What it does |
|---|---|
| `src/types/mod.rs` | `LogicalType`, `LogicalTypeId` and `PhysicalType`, with type properties and re-exports of the types below. |
| `src/types/bignum.rs` | BIGNUM values as sign-and-magnitude bytes that compare like the numbers: conversions and `add`, `subtract`, `negate`. |
| `src/types/bit.rs` | BIT values: `string_to_bit`, `bit_to_string`, `get_bit`, `bit_count`, `bitwise` and friends. |
| `src/types/date.rs` | `Date` (days since 1970-01-01): parsing, `from_ymd`, `to_ymd` and calendar helpers. |
| `src/types/date_part.rs` | `DatePart`, the components named in `date_part`, `extract` and interval literals. |
| `src/types/extension.rs` | `ExtensionTypeText` and `register_extension_type`: text casts of types an extension adds under its own name. |
| `src/types/identifier.rs` | `sql_identifier`, which quotes an identifier when needed, and `set_keyword_check`, through which the parser supplies its keywords. |
| `src/types/interval.rs` | `Interval` (months, days, microseconds): parsing, normalization and comparison. |
| `src/types/native.rs` | `NativeType`, the fixed-width types vectors store, and `ListEntry`, a list's slice of its child vector. |
| `src/types/string_t.rs` | `StringT`, the 16-byte string view with inlined short strings, and `StringHeap`, an arena for string bytes. |
| `src/types/time.rs` | `Time` (microseconds since midnight), TIME WITH TIME ZONE, parsing and the `MICROS_PER_*` constants. |
| `src/types/timestamp.rs` | `Timestamp` (microseconds since the epoch): parsing with and without offsets, and `timestamp_to_string`. |
| `src/types/uuid.rs` | `uuid_from_str` and `uuid_to_string`. |

### `src/vector/`

| File | What it does |
|---|---|
| `src/vector/mod.rs` | `Vector`, a column of values in flat, constant, dictionary or sequence form (`VectorType`), with typed access and `DictionaryHashes`. |
| `src/vector/buffer.rs` | `StringBuffer`: owns the bytes of a vector's non-inlined strings and keeps borrowed buffers alive. |
| `src/vector/cache.rs` | `VectorCache`: reuses the buffer of a scan's last vector for its next one. |
| `src/vector/chunk.rs` | `DataChunk`: a set of equally long column vectors, the unit operators pass between them. |
| `src/vector/copy.rs` | `StringCopy` and the `copy_from` / `copy_range_from` routines that copy rows between vectors. |
| `src/vector/selection.rs` | `SelectionVector`: maps output rows to source rows; `compose` and `window`. |
| `src/vector/validity.rs` | `ValidityMask`: one bit per row for NULLs, with no bitmap when all rows are valid. |
| `src/vector/tests.rs` | Tests of vectors. |
