# pintail-capi

`pintail-capi` is the C API of PintailDB: the v1 C API of the C++ baseline (`pintaildb.h`), implemented over the
public Rust API. Every function has the name and the signature the header gives it (`pintaildb_open`,
`pintaildb_query`, `PintailDBSuccess`, ...), so a C program built against `pintaildb.h` links with
`libpintail_capi`. It ports `cpp-baseline/src/main/capi/v1`. It sits at the top of the stack, beside the shell: it
uses [`pintail`](../pintail/README.md) (databases, connections, results, the `udf` traits, settings, profiling,
logging) and [`pintail-common`](../pintail-common/README.md) (`STANDARD_VECTOR_SIZE`, the string layout), plus
`arrow` for the Arrow C data interface and `libc`. No workspace crate depends on it.

## At a glance

| | |
|---|---|
| Lines of Rust | 13,612 (`find src -name '*.rs' \| xargs cat \| wc -l`) |
| Library outputs | `libpintail_capi` as a `cdylib` (`.so` / `.dylib`), a `staticlib` (`.a`) and an `rlib` (`[lib]` in [`Cargo.toml`](Cargo.toml)) |
| Entry points | the `extern "C"` functions of `pintaildb.h` (v1: all 548, per [`docs/REMAINING_WORK.md`](../../docs/REMAINING_WORK.md) item 41); the header types are in [`src/types.rs`](src/types.rs) |
| C++ ported | `cpp-baseline/src/main/capi/v1/*-c.cpp`, the types of `cpp-baseline/src/include/pintaildb.h`, and the parts of the Arrow conversion (`cpp-baseline/src/common/arrow/`, `cpp-baseline/src/function/table/arrow*.cpp`) and of `db_instance_cache.cpp` the C API needs |

## Building and using

```
cargo build --release -p pintail-capi
# target/release/libpintail_capi.{so,dylib} and target/release/libpintail_capi.a
```

The header is not in this repository. [`third_party/cpp-baseline/make_header.py`](../../third_party/cpp-baseline/make_header.py)
writes it from the C API header of a C++ baseline checkout, renaming every name to its `pintaildb` form (the types,
values and layouts stay the C++ baseline's):

```
python3 third_party/cpp-baseline/make_header.py ../cpp-baseline pintaildb.h
```

The release workflow ([`.github/workflows/release.yml`](../../.github/workflows/release.yml)) ships the shared and
static libraries in `lib/` and the header in `include/pintaildb.h`. A C program includes the header and links
`-lpintail_capi`:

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

`pintaildb_library_version()` gives `v` and the crate version.

## Layout

Each file starts with a `// Ported from cpp-baseline/...` header naming its C++ source.

| File | What it holds | Ported from |
|---|---|---|
| [`src/lib.rs`](src/lib.rs) | the module list; re-exports `types` | |
| [`src/ffi.rs`](src/ffi.rs) | the FFI boundary: the `Handle` trait, `get` / `get_mut` / `into_handle` / `take`, out-pointer writes, C strings and slices, `malloc` copies, `CPointer`, and `guard` (catches a panic so it does not unwind into C) | |
| [`src/types.rs`](src/types.rs) | the structs, enums (each a `u32` with constants), opaque handles and callback types of the header | `pintaildb.h` |
| [`src/database.rs`](src/database.rs) | `DatabaseWrapper`, `ConnectionWrapper`, `SharedConnection`, `Config`, `InstanceCache`; open, connect, `pintaildb_query`, `pintaildb_interrupt`, config options | `pintaildb-c.cpp`, `config-c.cpp`, `db_instance_cache.cpp` |
| [`src/result.rs`](src/result.rs) | `pintaildb_result` and its data, the deprecated column arrays, the `pintaildb_value_*` accessors, chunks of a result, streaming flags | `result-c.cpp`, `stream-c.cpp`, `value-c.cpp`, `cast/*.cpp` |
| [`src/prepared.rs`](src/prepared.rs) | prepared statements, parameter binding and types, extracted statements | `prepared-c.cpp` |
| [`src/pending.rs`](src/pending.rs) | pending results | `pending-c.cpp` |
| [`src/appender.rs`](src/appender.rs) | table appenders and query appenders | `appender-c.cpp`, `appender.cpp` |
| [`src/vector.rs`](src/vector.rs) | data chunks, vectors, validity masks; `PrepareCAPIVector` (flattening before C reads) | `data_chunk-c.cpp`, `helper-c.cpp` |
| [`src/logical_type.rs`](src/logical_type.rs) | `pintaildb_logical_type` | `logical_types-c.cpp` |
| [`src/value.rs`](src/value.rs) | `pintaildb_value` | `pintaildb_value-c.cpp` |
| [`src/datetime.rs`](src/datetime.rs) | date, time and timestamp parts; HUGEINT and DECIMAL conversions | `datetime-c.cpp`, `hugeint-c.cpp` |
| [`src/error.rs`](src/error.rs) | `pintaildb_error_data` | `error_data-c.cpp` |
| [`src/helper.rs`](src/helper.rs) | enum conversions (type ids, statement types, error types), `pintaildb_vector_size`, `pintaildb_library_version` | `helper-c.cpp` |
| [`src/function_info.rs`](src/function_info.rs) | the infos callbacks receive (function, bind, init), `pintaildb_client_context`, `pintaildb_expression`, `OwnedData` (C data freed by its callback) | `expression-c.cpp`, the info structs of the function files |
| [`src/scalar_function.rs`](src/scalar_function.rs) | user-defined scalar functions and sets (`CScalarUdf`) | `scalar_function-c.cpp` |
| [`src/aggregate_function.rs`](src/aggregate_function.rs) | user-defined aggregate functions and sets | `aggregate_function-c.cpp` |
| [`src/table_function.rs`](src/table_function.rs) | user-defined table functions (`CTableUdf`) | `table_function-c.cpp`, `capi_internal_table.hpp` |
| [`src/cast_function.rs`](src/cast_function.rs) | user-defined casts (`CCastUdf`), `pintaildb_register_logical_type` | `cast_function-c.cpp`, `logical_types-c.cpp` |
| [`src/copy_function.rs`](src/copy_function.rs) | user-defined `COPY ... (FORMAT name)` functions (`CCopyToUdf`, and a table function for COPY FROM) | `copy_function-c.cpp` |
| [`src/replacement_scan.rs`](src/replacement_scan.rs) | `pintaildb_add_replacement_scan` | `replacement_scan-c.cpp` |
| [`src/table_description.rs`](src/table_description.rs) | `pintaildb_table_description` | `table_description-c.cpp` |
| [`src/catalog.rs`](src/catalog.rs) | `pintaildb_catalog` and catalog entries | `catalog-c.cpp` |
| [`src/config_option.rs`](src/config_option.rs) | configuration options registered by a client | `config_options-c.cpp` |
| [`src/file_system.rs`](src/file_system.rs) | the file system of a client context, open options, file handles | `file_system-c.cpp` |
| [`src/logging.rs`](src/logging.rs) | log storages written by a C callback | `logging-c.cpp` |
| [`src/profiling_info.rs`](src/profiling_info.rs) | `pintaildb_profiling_info` | `profiling_info-c.cpp` |
| [`src/threading.rs`](src/threading.rs) | `pintaildb_execute_tasks*`, task states | `threading-c.cpp` |
| [`src/arrow_c/mod.rs`](src/arrow_c/mod.rs) | the Arrow functions: types and chunks to Arrow and back, the arrow options | `arrow-c.cpp` |
| [`src/arrow_c/export.rs`](src/arrow_c/export.rs), [`import.rs`](src/arrow_c/import.rs) | vectors to Arrow arrays (with arrow-rs) and Arrow arrays to vectors | `arrow_converter.cpp`, `arrow_appender.cpp`, `arrow_duck_schema.cpp`, `arrow_conversion.cpp` |
| [`src/arrow_c/raw.rs`](src/arrow_c/raw.rs) | the C structs (`ArrowSchema`, `ArrowArray`, `ArrowArrayStream`) as a producer hands them in, and checked views of them | `common/arrow/arrow.hpp` |
| [`src/arrow_c/result.rs`](src/arrow_c/result.rs), [`scan.rs`](src/arrow_c/scan.rs), [`options.rs`](src/arrow_c/options.rs) | `pintaildb_query_arrow` results, `pintaildb_arrow_scan` views, `ClientProperties` | `arrow-c.cpp`, `function/table/arrow.cpp`, `client_properties.hpp` |

## Key types and APIs

The Rust items are `pub` so the integration tests can call the functions as C does; Rust programs use
[`pintail`](../pintail/README.md) instead.

- **Handles.** Each opaque handle of the header (`pintaildb_database`, `pintaildb_connection`, ...) is a pointer to a
  Rust object. `ffi::Handle` ties a handle type to its target type; `into_handle` boxes an object and gives C the
  pointer, `take` takes it back in the `pintaildb_destroy_*` functions and nulls C's slot, and `get` / `get_mut`
  turn a handle into a reference. Some handles are borrowed (`borrowed_handle`), such as the vectors of a chunk,
  which C must not destroy.
- **`DatabaseWrapper`** holds a `pintail::Database`. **`ConnectionWrapper`** holds a `SharedConnection` (an
  `Arc<Mutex<pintail::Connection>>` that prepared statements and appenders share), its connection id and its
  `InterruptHandle`. A static map from connection id to database and connection lets a `pintaildb_client_context`
  (which holds only the id) reach them from inside a callback.
- **`Config`** keeps the options set on a `pintaildb_config` by name, in order. **`InstanceCache`** keeps the
  databases it opened by their cache key (the absolute, normalized path; in-memory databases without a name are not
  kept) and refuses a second open with a different configuration.
- **Results.** `translate_result` fills the C `pintaildb_result` struct; its `internal_data` points to the Rust
  result. A result is read either with the deprecated column arrays (built on demand) or with data chunks, not both.
- **User-defined functions.** The handle of a scalar, aggregate, table, cast or copy function records what the
  setters set. Registering it hands the engine an object that implements the `pintail::udf` traits (`CScalarUdf`,
  `CTableUdf`, `CCastUdf`, `CCopyToUdf`, ...), which calls the C callbacks. `CPointer` carries a C pointer across
  threads; C's extra info and bind data are freed by their delete callbacks when the last user lets go.

## How it works

**The boundary.** All `unsafe` is at the FFI boundary, where a pointer from C becomes a reference or a result is
written through a pointer from C. `src/ffi.rs` holds the helpers, and each `unsafe` block has a `// SAFETY:`
comment. A null handle or a null required pointer makes a function return `PintailDBError` (or do nothing) rather
than crash. Calls into the engine run inside `ffi::guard`, so a panic becomes an error result instead of unwinding
into C.

**Queries.** `pintaildb_query` locks the connection, runs the SQL with `Connection::query`, reads the statement's
properties (type, return type, rows changed), and writes the `pintaildb_result`. Prepared statements keep their bound
values in the wrapper until they are executed; `?`, `$1` and named parameters are numbered as the C++ baseline
numbers them. Results are always materialized first: a pending result is ready as soon as it is made, and a
streaming result hands out the chunks of the materialized one.

**Vectors.** A chunk handle owns a `DataChunk`; a vector handle points into a chunk, into a parent vector, or
(from `pintaildb_create_vector`) is owned by the handle. Before C reads a vector, it is made flat for its rows
(dictionary and sequence vectors are flattened), since C reads every vector as flat. C reads and writes values
through `pintaildb_vector_get_data` in the physical layout of the type, which is the same as the C++ baseline's.

**Arrow.** Export builds arrays with arrow-rs a whole vector at a time and hands them to C through `arrow::ffi`,
whose release callbacks free them; types follow the C++ baseline's `SetArrowFormat` and the arrow options. Import
reads the C structs directly (`raw.rs`), because the C++ baseline accepts arrays arrow-rs's import does not (unaligned
buffers, a struct parent without buffers), and copies the values into vectors. `pintaildb_arrow_scan` makes a
temporary view over a user table function whose parameter names the stream in a registry.

**Replacement scans, config options and log storages** are registered on the database, so every connection to it
sees them.

**Threads.** The engine runs each statement to its end on its own threads and keeps no task queue, so
`pintaildb_execute_tasks` finds nothing to run, and `pintaildb_execute_tasks_state` waits until
`pintaildb_finish_execution` ends it.

## Status and gaps

From [`docs/REMAINING_WORK.md`](../../docs/REMAINING_WORK.md) item 41 and [`docs/CPP_COMPARISON.md`](../../docs/CPP_COMPARISON.md).
All 548 functions of the v1 header are exported. Against the C++ baseline's own C API tests (the default 27 files of
`run.sh`), 167 of 179 test cases pass.

Not done:
- Real streaming and pending results: the engine finishes a query before the first chunk goes out, and
  `pintaildb_query_progress` reports no progress (`-1`). Two cases of `test_capi_streaming.cpp` fail on this.
- Preparing EXPLAIN, EXECUTE, PIVOT and an ALTER that expands; preparing `CREATE TABLE ... AS SELECT ?` in a v1.5
  database (the storage version gate).
- `pintaildb_vector_reference_vector` copies the vector rather than sharing its buffer.
- A failed checkpoint at shutdown is not logged (one case of `test_capi_logging.cpp`).
- User-defined functions: no projection pushdown (a table function always gets every column), one thread per table
  function (`max_threads`), no copy callback for scalar bind data (bind data is shared), the functions are not
  listed in `pintaildb_functions()`, and calls cannot be qualified with a schema.
- Arrow: unions and run-end encoded arrays (both ways), import of geometry, variant and bignum, decimal formats
  without the `,128` the C++ baseline writes, the arrow options of a `pintaildb_result` (the defaults are used), and
  zero-copy import (values are copied).
- The v2 C API (`cpp-baseline/src/main/capi/v2`) and the extension C API.

## Testing

Rust tests, which call the exported functions as C does:

```
cargo test -p pintail-capi
```

- `src/arrow_c/mod.rs` (1 unit test): a chunk goes out through the C data interface and comes back with the same
  values.
- [`tests/capi.rs`](tests/capi.rs) (5): queries and the deprecated result, chunks and vectors, prepared statements,
  appenders, values, types and dates.
- [`tests/replacement_scan.rs`](tests/replacement_scan.rs) (3): replacement scans registered on the database, and
  table descriptions.
- [`tests/file_system.rs`](tests/file_system.rs) (2): local files read and written at their position, including
  `disabled_filesystems`; an `s3://` file opened with the connection's secret on the test S3 server of
  `pintail-httpfs` (a dev-dependency with its `test-server` feature).
- [`tests/layout.rs`](tests/layout.rs) (1): the sizes and field offsets of the structs in `src/types.rs` against
  those a C compiler gives the structs of `pintaildb.h`. It makes the header with `make_header.py` from the C++
  baseline checkout (`CPP_BASELINE_SOURCE`, or a `cpp-baseline` directory next to the repository or above it); without
  a checkout, Python or a C compiler it says so and passes.

The main check is the C++ baseline's own Catch2 C API tests, run against the library by
[`third_party/cpp-baseline/capi_tests/run.sh`](../../third_party/cpp-baseline/capi_tests/run.sh):

```
third_party/cpp-baseline/capi_tests/run.sh                 # the default 27 test files, debug build
third_party/cpp-baseline/capi_tests/run.sh --release test_capi_arrow.cpp
```

It builds `libpintail_capi`, then compiles each test file with Catch2 and the checkout's header, a shim of the C++
test helpers (`shim/`) and a generated `rename.h` that maps the test's function names to the `pintaildb_*` ones
(`gen_stubs.py rename`). Functions the library does not export are linked as weak stubs that throw, so only the
cases that call them fail. Each test case runs in its own process (`run_cases.py`, with a timeout of
`CAPI_TEST_TIMEOUT` seconds, 120 by default), so a crash takes only that case down. Cases that cannot compile
without the C++ baseline's internals are left out, as listed in
[`excluded.txt`](../../third_party/cpp-baseline/capi_tests/excluded.txt). The script finds the C++ baseline
checkout next to the worktree or above it; otherwise set the variable named at the top of `run.sh`. It needs
`clang++` (or `$CXX`), `python3` and `nm`, writes only under `target/capi_tests` (`CAPI_TEST_BUILD` changes it),
and sums up the results in `target/capi_tests/results.md`.

## Notes for contributors

- `unsafe` is allowed in this crate for the FFI boundary only (the project's `CLAUDE.md`, §3): converting the pointers and
  handles C passes in. Use the helpers in `src/ffi.rs`, put a `// SAFETY:` comment above each block, and keep what
  sits behind the boundary safe Rust over `pintail`'s API.
- Struct layouts must match the header; `tests/layout.rs` checks them when a checkout is available.
- Engine support the C API needs (for example the `udf` traits, `Database::add_replacement_scan`) goes in the
  engine crates as general hooks and is reached through `pintail`.
- `cargo clippy --workspace --all-targets -- -D warnings` is the CI gate.
