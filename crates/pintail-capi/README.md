# pintail-capi

`pintail-capi` is the C API of PintailDB: the library `libpintail_capi` (built as a shared library, a static library
and an rlib) whose `extern "C"` functions are declared in the header `pintaildb.h`. C programs use it to open
databases, run queries, read results as values, vectors or Arrow arrays, append rows, and register their own scalar,
aggregate, table, cast and copy functions. The header is written by `third_party/cpp-baseline/make_header.py`. The
crate uses `pintail` and `pintail-common`; no other crate depends on it.

## Files

### Core

| File | What it does |
|---|---|
| `src/lib.rs` | The crate root: declares the modules, one per area of the header. |
| `src/types.rs` | The types of `pintaildb.h` laid out as the header lays them out: `pintaildb_string_t`, `pintaildb_date`, `pintaildb_timestamp`, the enums, opaque handles and callback types. |
| `src/ffi.rs` | The FFI boundary: helpers that turn pointers C passes in into references and handles (`into_handle`, `borrowed_handle`), and write results through C pointers (`strdup`, `malloc_copy`). |
| `src/helper.rs` | Small library functions (`pintaildb_malloc`, `pintaildb_free`, `pintaildb_vector_size`, `pintaildb_library_version`) and conversions between engine enums and the header's (`type_id_to_c`, `error_type_to_c`, ...). |
| `src/database.rs` | Databases, the instance cache, configurations and connections: `pintaildb_open`, `pintaildb_open_ext`, `pintaildb_get_or_create_from_cache`, `pintaildb_connect`, `pintaildb_query`; `DatabaseWrapper`, `ConnectionWrapper`. |
| `src/error.rs` | `pintaildb_error_data`: `ErrorData`, an error's type and message. |
| `src/threading.rs` | `pintaildb_execute_tasks`, `pintaildb_create_task_state` and `pintaildb_finish_execution`: threads a client lends to the database. |

### Queries and results

| File | What it does |
|---|---|
| `src/prepared.rs` | Prepared statements (`pintaildb_prepare`, the `pintaildb_bind_*` functions, `pintaildb_execute_prepared`) and extracted statements (`pintaildb_extract_statements`); `PreparedWrapper`, `ExtractedStatements`. |
| `src/pending.rs` | `pintaildb_pending_result`: `PendingWrapper`, a statement's pending execution, polled with `pintaildb_pending_execute_task`. |
| `src/result.rs` | `pintaildb_result`: column names and types, row counts, the `pintaildb_value_*` accessors, the column arrays built on demand, and the result's data chunks. |
| `src/vector.rs` | `pintaildb_data_chunk`, `pintaildb_vector` and validity masks: creating chunks and vectors, reading and writing their data, list, struct and array children. |
| `src/value.rs` | `pintaildb_value`: creating values of every type (`pintaildb_create_varchar`, `pintaildb_create_hugeint`, ...), reading them back (`pintaildb_get_*`), and nested values. |
| `src/logical_type.rs` | `pintaildb_logical_type`: creating types (`pintaildb_create_list_type`, `pintaildb_create_struct_type`, `pintaildb_create_enum_type`, ...) and reading their parts. |
| `src/datetime.rs` | Dates, times and timestamps taken apart and put together (`pintaildb_from_date`, `pintaildb_to_date`, ...), and HUGEINT and DECIMAL conversions. |
| `src/appender.rs` | `pintaildb_appender`: `AppenderWrapper` appends rows to a table, or to a query that reads them as a table, a value at a time or a chunk at a time, and flushes them. |
| `src/table_description.rs` | `pintaildb_table_description`: `TableDescriptionWrapper`, a table's columns, their names, types and defaults. |
| `src/profiling_info.rs` | `pintaildb_profiling_info`: the profile tree of the connection's last statement, its metrics and children. |

### User-defined functions and extensions

| File | What it does |
|---|---|
| `src/scalar_function.rs` | Scalar functions and sets (`pintaildb_create_scalar_function`, `pintaildb_register_scalar_function`): `ScalarFunctionHandle`, registered as a `CScalarUdf` that calls the C bind, init and function. |
| `src/aggregate_function.rs` | Aggregate functions and sets (`pintaildb_create_aggregate_function`): `AggregateFunctionHandle`, whose state, update, combine, finalize and destructor callbacks the engine calls. |
| `src/table_function.rs` | Table functions (`pintaildb_create_table_function`): `TableFunctionHandle`, registered as a `CTableUdf` that runs the C bind, init, local init and function. |
| `src/cast_function.rs` | Casts (`pintaildb_create_cast_function`) and custom types (`pintaildb_register_logical_type`): `CastFunctionHandle`, registered as a `CCastUdf`. |
| `src/copy_function.rs` | Copy functions (`pintaildb_create_copy_function`) for `COPY ... TO / FROM ... (FORMAT name)`: `CopyFunctionHandle`, registered as a `CCopyToUdf` and a table function. |
| `src/function_info.rs` | What callbacks are given: `pintaildb_function_info`, `pintaildb_bind_info`, `pintaildb_init_info`, `pintaildb_client_context` and `pintaildb_expression`. |
| `src/replacement_scan.rs` | `pintaildb_add_replacement_scan`: a C callback that names a table function to call for an unknown table name; `ReplacementScanInfo`. |
| `src/config_option.rs` | `pintaildb_config_option`: options a client registers, which `SET`, `RESET` and `current_setting` then know. |
| `src/catalog.rs` | `pintaildb_catalog` and `pintaildb_catalog_entry`: the catalogs a client context sees and their entries. |
| `src/file_system.rs` | `pintaildb_file_system`: the database's virtual file system with the connection's settings, its open options and file handles (`CFileSystem`, `CFileHandle`). |
| `src/logging.rs` | `pintaildb_log_storage`: log storages whose callback receives each log entry once `SET logging_storage` selects them. |

### Arrow (`src/arrow_c/`)

| File | What it does |
|---|---|
| `src/arrow_c/mod.rs` | The Arrow functions of the C API: Arrow options, `pintaildb_to_arrow_schema`, `pintaildb_data_chunk_to_arrow`, `pintaildb_schema_from_arrow` and `pintaildb_data_chunk_from_arrow`. |
| `src/arrow_c/export.rs` | Engine types and data chunks as Arrow schemas and arrays (`field`, `schema`, `chunk_array`, `chunk_to_ffi`), a whole vector at a time with arrow-rs. |
| `src/arrow_c/import.rs` | Arrow schemas and arrays from C as engine types and vectors (`ArrowType`, `ConvertedSchema`), read a column at a time from unaligned buffers. |
| `src/arrow_c/raw.rs` | The Arrow C data interface structs as a producer hands them in (`ArrowSchema`, `ArrowArray`, `ArrowArrayStream`) and checked safe views of them (`SchemaView`, ...). |
| `src/arrow_c/options.rs` | `ArrowOptions`: the connection settings the Arrow conversion reads. |
| `src/arrow_c/result.rs` | `pintaildb_arrow`: `ArrowResult`, a query result fetched as Arrow arrays (`pintaildb_query_arrow`, `pintaildb_query_arrow_array`). |
| `src/arrow_c/scan.rs` | `pintaildb_arrow_scan` and `pintaildb_arrow_array_scan`: temporary views that read an Arrow stream or array C keeps, through a table function. |
