# Settings

Settings change how PintailDB works: how much memory and how many threads it uses, how it reads files, how it orders NULLs, and more. This page lists every setting, grouped by what it is about.

## Reading and changing settings

`SET name = value` changes a setting, `RESET name` sets it back to its default. The Scope column says where a plain `SET` applies: GLOBAL settings apply to the whole database (every connection), LOCAL settings to the current connection only. `SET GLOBAL name = value` and `SET SESSION name = value` (and `RESET GLOBAL name`, `RESET SESSION name`) choose the scope. Many settings take either; some take only one, such as `threads` (GLOBAL only) or `enable_profiling` (SESSION only), and the error says so: `option threads cannot be set locally`. `SET name TO value` is the same as `=`.

```sql,no-run
SET threads = 4;
SET memory_limit = '2GB';
SET SESSION default_null_order = 'nulls_first';
RESET threads;
```

`current_setting('name')` returns the value of one setting, and the table function `pintaildb_settings()` lists them all, with their value, description, type and scope. `SELECT * FROM pintaildb_settings() WHERE name LIKE '%memory%'` finds the ones about memory. The statements are described in [Other statements](../sql/other.md).

Setting names are not case sensitive. In the tables below, "Default" is the value a new database starts with; where it depends on the machine, the table says how. Names after a comma are aliases: other names for the same setting.

Left out: `debug_checkpoint_scan_sleep_ms`, which only the engine's own tests use.

## Memory, threads and temporary files

How much memory and how many threads PintailDB uses, and where it spills. See [Memory, threads and temporary files](resources.md).

| Name | Type | Default | Scope | Description |
|---|---|---|---|---|
| `allocator_background_threads` | BOOLEAN | `false` | GLOBAL | Whether to enable the allocator background threads. |
| `allocator_bulk_deallocation_flush_threshold` | VARCHAR | not set | GLOBAL | If a bulk deallocation larger than this occurs, flush outstanding allocations. |
| `allocator_flush_threshold` | VARCHAR | `134217728B` | GLOBAL | Peak allocation threshold at which to flush the allocator after completing a task. |
| `async_threads` | BIGINT | not set | GLOBAL | The number of total async threads used by the system for tasks like I/O. |
| `enable_block_allocator` | BOOLEAN | not set | GLOBAL | Enable new allocations from the fixed-size block pool (64-bit only; disabled by default on MinGW). Disabling preserves existing allocations and the virtual memory reservation. |
| `external_threads` | UBIGINT | `1` | GLOBAL | The number of external threads that work on PintailDB tasks. |
| `max_memory`, `memory_limit` | VARCHAR | 80% of the machine's memory | GLOBAL | The maximum memory of the system (e.g. 1GB). |
| `max_streaming_buffer_size`, `streaming_buffer_size` | VARCHAR | `10.0 MiB` | LOCAL | The maximum number of bytes a streaming query result buffers (e.g. 1GB). Queued output stays under this cap, and each engine thread may hold, beyond the queue, the units it is still building or handing over from its current chunk. |
| `max_temp_directory_size` | VARCHAR | no limit (shown as "90% of available disk space") | GLOBAL | The maximum amount of data stored inside the 'temp_directory' (when set) (e.g. 1GB). |
| `operator_memory_limit` | VARCHAR | not set | LOCAL | The maximum memory available for query intermediates (sorts, hash tables) per connection (e.g. 256MB). |
| `pin_threads` | VARCHAR | `auto` | GLOBAL | Whether to pin threads to cores. Linux only, and the default is AUTO. AUTO means the setting is on when there are more than 64 cores. |
| `preserve_insertion_order` | BOOLEAN | `true` | GLOBAL | Whether or not to preserve insertion order. If set to false, then the system is allowed to re-order any results that do not contain ORDER BY clauses. |
| `read_ahead_depth` | BIGINT | `-1` | GLOBAL | The number of scan jobs prefetched ahead of decoding. -1 = automatic, with the backlog being bound by a memory budget, 0 = disabled. |
| `scheduler_process_partial` | BOOLEAN | `false` | GLOBAL | Partially process tasks before rescheduling. Enabling this allows for more scheduler fairness between separate queries. |
| `temp_directory` | VARCHAR | the database file's path with `.tmp` added; `.tmp` for a database in memory | GLOBAL | Set the directory to which temporary files are written. |
| `temp_file_encryption` | BOOLEAN | `false` | GLOBAL | Encrypt all temporary files, if the database is encrypted. |
| `threads`, `worker_threads` | BIGINT | the number of CPU cores | GLOBAL | The number of total background threads used by the system. |

## Database files and transactions

How database files are written, checkpointed and compressed. See [Database files](../storage/file.md) and [Compression](../storage/compression.md).

| Name | Type | Default | Scope | Description |
|---|---|---|---|---|
| `access_mode` | VARCHAR | not set | GLOBAL | Access mode of the database (AUTOMATIC, READ_ONLY or READ_WRITE). |
| `auto_checkpoint_skip_wal_threshold` | UBIGINT | `100000` | GLOBAL | The estimated WAL write size at which point we will skip writing to the WAL and only checkpoint. Skipping writing to the WAL means concurrent commits are blocked while the checkpoint is happening. |
| `checkpoint_on_detach` | VARCHAR | `DEFAULT` | GLOBAL | Override checkpoint behavior when detaching a database. ENABLED requests a checkpoint, but the checkpoint does not occur if another connection still references the database. DISABLED never checkpoints, DEFAULT defers to the global checkpoint_on_shutdown setting. |
| `checkpoint_threshold`, `wal_autocheckpoint` | VARCHAR | `16.0 MiB` | GLOBAL | The WAL size threshold at which to automatically trigger a checkpoint, e.g. 1GB. |
| `current_transaction_invalidation_policy` | VARCHAR | `STANDARD_POLICY` | GLOBAL | Which types of exceptions invalidate the database for the current transaction. |
| `default_block_size` | UBIGINT | `262144` | GLOBAL | The default block size for new pintaildb database files. New means that the file is being created and does not yet exist. |
| `default_transaction_invalidation_policy` | VARCHAR | `ALL_ERRORS_INVALIDATE_TRANSACTION` | GLOBAL | When to invalidate transactions when errors occur. SYNTACTIC_ERRORS_DO_NOT_INVALIDATE means that parser and binder exceptions do not invalidate. ALL_ERRORS_INVALIDATE_TRANSACTION means all errors invalidate a transaction. |
| `disable_database_invalidation` | BOOLEAN | `false` | GLOBAL | Disables invalidating the database instance when encountering a fatal error. Should be used with great care, as PintailDB cannot guarantee correct behavior after a fatal error. |
| `disabled_compression_methods` | VARCHAR | empty | GLOBAL | Disable a specific, comma-separated set of compression methods. |
| `enable_fsst_vectors` | BOOLEAN | `false` | GLOBAL | Allow scans on FSST compressed segments to emit compressed vectors to utilize late decompression. |
| `enable_optimistic_write` | BOOLEAN | `true` | GLOBAL | Whether or not to optimistically write large appends to disk before committing. Disable this to keep bulk appends in memory, e.g. for in-memory benchmarks. |
| `force_compression` | VARCHAR | `auto` | GLOBAL | Forces the usage of a specific compression method. |
| `fsync_mode` | VARCHAR | `STANDARD` | GLOBAL | How to synchronize database file changes to stable storage (STANDARD, NONE or FULL). NONE may cause database corruption after an operating system or hardware crash. FULL uses fullfsync on macOS. |
| `geometry_minimum_shredding_size` | BIGINT | `30000` | GLOBAL | Minimum size of a row group to enable GEOMETRY shredding. Set to -1 to disable shredding entirely. Defaults to 1/4th of a row group. |
| `immediate_transaction_mode` | BOOLEAN | `false` | GLOBAL | Whether transactions should be started lazily when needed, or immediately when BEGIN TRANSACTION is called. |
| `initial_column_segment_size` | UBIGINT | `2048` | GLOBAL | The initial memory (in bytes) reserved for the first transient column segment. Must be a power of two. Internally, we subtract the block header size (typically 8 bytes) for segments with or exceeding 1024 bytes. Subsequent segments double in size until reaching the block size. |
| `max_vacuum_tasks` | UBIGINT | `100` | GLOBAL | The maximum number of vacuum tasks to schedule during a checkpoint. |
| `standard_vector_size` | UBIGINT | `2048` | GLOBAL | The compiled-in STANDARD_VECTOR_SIZE (read-only). |
| `storage_block_prefetch` | VARCHAR | `REMOTE_ONLY` | GLOBAL | Configures the scenario in which to use storage block prefetching. |
| `storage_compatibility_version` | VARCHAR | not set | GLOBAL | Sets the PintailDB version for which data is serialized to the PintailDB file during checkpointing. Can differ from the version of the PintailDB instance. |
| `variant_minimum_shredding_size` | BIGINT | `30000` | GLOBAL | Minimum size of a row group to have VARIANT shredding enabled. Set to -1 to disable shredding entirely. Defaults to 1/4th of the row group size. |
| `wal_autocheckpoint_entries` | UBIGINT | `0` | GLOBAL | Trigger automatic checkpoint when WAL entry count reaches or exceeds N (0 = disabled). |
| `write_buffer_row_group_count` | UBIGINT | `5` | GLOBAL | The amount of row groups to buffer in bulk ingestion prior to flushing them together. Reducing this setting can reduce memory consumption. |
| `write_buffer_row_group_memory_limit` | VARCHAR | not set | GLOBAL | The maximum data to buffer in row groups (in bytes) to buffer prior to flushing them together. When either this limit is reached, or write_buffer_row_group_count is reached, we flush the data to disk. Defaults to 20% of the memory limit divided by the thread count. |
| `zstd_min_string_length` | UBIGINT | `4096` | GLOBAL | The (average) minimum length at which to enable ZSTD compression, defaults to 4096. |

## Files, Parquet and Arrow

Reading and writing files. See [Parquet](../data/parquet.md) and [COPY](../data/copy.md).

| Name | Type | Default | Scope | Description |
|---|---|---|---|---|
| `arrow_large_buffer_size` | BOOLEAN | `false` | GLOBAL | Whether Arrow buffers for strings, blobs, UUIDs and bits should be exported using large buffers. |
| `arrow_lossless_conversion` | BOOLEAN | `false` | GLOBAL | Whenever a PintailDB type does not have a clear native or canonical extension match in Arrow, export the types with a pintaildb.type_name extension name. |
| `arrow_output_list_view` | BOOLEAN | `false` | GLOBAL | Whether the export to the Arrow format should use ListView as the physical layout for LIST columns. |
| `arrow_output_version` | VARCHAR | `1.0` | GLOBAL | Whether strings should be produced by PintailDB in Utf8View format instead of Utf8. |
| `binary_as_string` | BOOLEAN | `false` | GLOBAL | In Parquet files, interpret binary data as a string. |
| `cache_local_files` | BOOLEAN | `false` | GLOBAL | Whether the external file cache also caches local files. Remote files are always cached. |
| `disable_parquet_prefetching` | BOOLEAN | `false` | GLOBAL | Disable the prefetching mechanism in Parquet |
| `enable_external_file_cache` | BOOLEAN | `true` | GLOBAL | Allow the database to cache external files like Parquet in memory. |
| `enable_geoparquet_conversion` | BOOLEAN | `true` | GLOBAL | Attempt to decode/encode geometry data in/as GeoParquet files if the spatial extension is present. |
| `external_file_cache_local_max_block_size` | UBIGINT | `16384` | GLOBAL | Maximum size in bytes of an external file cache block for local (non-remote) files. Larger reads are split into blocks of this size, which are fetched in parallel. |
| `external_file_cache_remote_max_block_size` | UBIGINT | `2097152` | GLOBAL | Maximum size in bytes of an external file cache block for remote files (e.g. HTTP/S3). Larger reads are split into blocks of this size, which are fetched in parallel. |
| `external_file_cache_remote_min_block_size` | UBIGINT | `4096` | GLOBAL | Reads of remote files are rounded out to aligned blocks of this size, so tiny reads do not each cost a request. |
| `external_file_cache_request_sizing` | VARCHAR | `AUTO` | GLOBAL | How reads of cached files are sized: AUTO lets each reader choose, GRID reads the aligned blocks of the cache block size around each read, EXACT reads exactly the requested bytes. Reads of files that are not cached are always exact. |
| `external_file_cache_spill` | BOOLEAN | `false` | GLOBAL | Whether evicted external file cache blocks of remote files spill to the temporary directory instead of being dropped, so that they are re-read from there rather than re-fetched from the source. |
| `file_search_path` | VARCHAR | empty | GLOBAL | A comma separated list of directories to search for input files. |
| `ignore_unknown_crs` | BOOLEAN | `false` | GLOBAL | Ignore unknown Coordinate Reference Systems (CRS) when creating geometry types or importing geospatial data. |
| `parquet_can_have_nan` | BOOLEAN | `false` | GLOBAL | In Parquet files without a nan_count, assume FLOAT/DOUBLE columns can hold NaN outside their min/max. The default for the can_have_nan option of Parquet scans. |
| `parquet_metadata_cache` | BOOLEAN | `false` | GLOBAL | Cache Parquet metadata - useful when reading the same files multiple times |
| `parquet_prefetch_column_gap` | UBIGINT | not set | GLOBAL | Byte gap under which Parquet prefetch I/O ranges are coalesced (NULL lets the cost model adapt it) |
| `parquet_use_page_index` | BOOLEAN | `true` | GLOBAL | Use the page index (ColumnIndex and OffsetIndex) of Parquet files to skip the pages that cannot contain rows matching the filters |
| `partitioned_write_flush_threshold` | UBIGINT | `524288` | GLOBAL | The number of rows threshold after which a thread state is flushed when writing using PARTITION_BY. |
| `partitioned_write_max_open_files` | UBIGINT | `100` | GLOBAL | The maximum amount of files the system can keep open before flushing to disk when writing using PARTITION_BY. |
| `prefetch_all_parquet_files` | BOOLEAN | `false` | GLOBAL | (deprecated) Parquet files are now always prefetched, this setting has no effect |
| `validate_external_file_cache` | VARCHAR | `VALIDATE_ALL` | GLOBAL | The cache validation mode. VALIDATE_ALL is the default, it validates all cache entries., VALIDATE_REMOTE only validates remote cache entries. NO_VALIDATION disables cache validation. |

## HTTP and remote files

Reading files over HTTP and from object storage. See [Remote files and secrets](../data/remote.md).

| Name | Type | Default | Scope | Description |
|---|---|---|---|---|
| `custom_user_agent` | VARCHAR | empty | GLOBAL | HTTP request metadata that can be set by callers/wrappers to tag their own traffic when PintailDB makes a request. |
| `disabled_filesystems` | VARCHAR | empty | GLOBAL | Disable specific file systems, thereby preventing their access, e.g. LocalFileSystem. |
| `enable_http_metadata_cache` | BOOLEAN | `false` | GLOBAL | Whether or not the global http metadata is used to cache HTTP metadata. |
| `http_client_pool_capacity` | BIGINT | the number of CPU cores | GLOBAL | HTTP client pool capacity derived from CPU and async thread counts unless explicitly set |
| `http_proxy` | VARCHAR | the `HTTP_PROXY` environment variable | GLOBAL | The HTTP proxy host. Defaults to the HTTP_PROXY environment variable. |
| `http_proxy_password` | VARCHAR | empty | GLOBAL | The password for the HTTP proxy. |
| `http_proxy_username` | VARCHAR | empty | GLOBAL | The username for the HTTP proxy. |
| `redact_http_logs` | BOOLEAN | `true` | GLOBAL | Redact HTTP header values in logs unless their names are explicitly allowed. |

## Extensions

Installing and loading extensions.

| Name | Type | Default | Scope | Description |
|---|---|---|---|---|
| `active_grammar_extensions` | VARCHAR[] | `[]` | LOCAL | The grammar extensions used by the parser. |
| `allow_community_extensions` | BOOLEAN | `true` | GLOBAL | Allow loading extensions build by the community. |
| `allow_extension_repositories` | VARCHAR | `undecided` | GLOBAL | Whether custom trusted extension repositories are 'allowed', 'forbidden' (which also distrusts existing repositories) or 'undecided' (the default: blocks adding new repositories, but keeps trusting existing ones). While the database is running the setting can only move from 'undecided' to 'allowed' or 'forbidden', or from 'allowed' to 'forbidden'. |
| `allow_extensions_metadata_mismatch` | BOOLEAN | `false` | GLOBAL | Allow to load extensions with no compatible metadata. |
| `allow_parser_override_extension` | VARCHAR | `DEFAULT` | GLOBAL | Allow extensions to override the current parser. |
| `allow_unsigned_extensions` | BOOLEAN | `false` | GLOBAL | Allow to load extensions with invalid or missing signatures. |
| `autoinstall_extension_repository` | VARCHAR | empty | GLOBAL | Overrides the custom endpoint for extension installation on autoloading. Falls back to custom_extension_repository, if not specified. |
| `autoinstall_known_extensions` | BOOLEAN | `true` | GLOBAL | Whether known extensions are allowed to be automatically installed when a query depends on them. |
| `autoload_known_extensions` | BOOLEAN | `true` | GLOBAL | Whether known extensions are allowed to be automatically loaded when a query depends on them. |
| `custom_extension_repository` | VARCHAR | empty | GLOBAL | Overrides the custom endpoint for extension installation. |
| `default_grammar_extensions` | VARCHAR[] | `[]` | GLOBAL | The grammar extensions sessions parse with when active_grammar_extensions is not set. |
| `extension_directories` | VARCHAR[] | `[]` | GLOBAL | Set the directories to store extensions in. |
| `extension_repository_directory` | VARCHAR | empty | GLOBAL | Set the directory in which trusted extension repositories are stored. This is the trust anchor for user-provided repositories, so while signature checking is enabled (allow_unsigned_extensions=false) it can only be set at startup, not while the database is running. |

## Security, secrets and access

What the database may read and change.

| Name | Type | Default | Scope | Description |
|---|---|---|---|---|
| `allow_persistent_secrets` | BOOLEAN | `true` | GLOBAL | Allow the creation of persistent secrets that are stored and loaded on restarts. |
| `allow_unredacted_secrets` | BOOLEAN | `false` | GLOBAL | Allow printing unredacted secrets. |
| `allowed_configs` | VARCHAR[] | `[]` | GLOBAL | List of configuration options that are ALWAYS allowed to be changed, even when lock_configuration is true. |
| `allowed_directories` | VARCHAR[] | `[]` | GLOBAL | List of directories, and directory prefixes, that are ALWAYS allowed to be queried, even when enable_external_access is false. |
| `allowed_paths` | VARCHAR[] | `[]` | GLOBAL | List of files that are ALWAYS allowed to be queried, even when enable_external_access is false. |
| `default_secret_storage` | VARCHAR | `local_file` | GLOBAL | Allows switching the default storage for secrets. |
| `enable_external_access` | BOOLEAN | `true` | GLOBAL | Allow the database to access external state, e.g. through loading/installing modules, COPY TO/FROM, CSV readers, pandas replacement scans, etc. |
| `home_directory` | VARCHAR | the `HOME` environment variable | GLOBAL | Sets the home directory of the database instance. |
| `lock_configuration` | BOOLEAN | `false` | GLOBAL | Whether configurations can be altered. |
| `password` | VARCHAR | empty | GLOBAL | The password to use. Kept for legacy compatibility. |
| `secret_directory` | VARCHAR | `~/.pintaildb/stored_secrets` | GLOBAL | Set the directory in which persistent secrets are stored. |
| `username`, `user` | VARCHAR | empty | GLOBAL | The username to use. Kept for legacy compatibility. |

## Query behaviour

How SQL is read and evaluated.

| Name | Type | Default | Scope | Description |
|---|---|---|---|---|
| `catalog_error_max_schemas` | UBIGINT | `100` | GLOBAL | The maximum number of schemas in the catalog that the system will scan to generate the "did you mean..." error message. |
| `current_dialect` | VARCHAR | not set | LOCAL | The SQL dialect used by the parser. |
| `default_collation` | VARCHAR | empty | GLOBAL | The collation setting used when none is specified. |
| `default_null_order`, `null_order` | VARCHAR | `NULLS_LAST` | GLOBAL | The NULL ordering used when none is specified (NULLS_FIRST or NULLS_LAST). |
| `default_order` | VARCHAR | `ASC` | GLOBAL | The order type used when none is specified (ASC or DESC). |
| `dialect_compatibility_mode` | VARCHAR | `NONE` | GLOBAL | Enable SQL dialect compatibility for a certain engine, e.g. `SET dialect_compatibility_mode='spark'`. |
| `disable_timestamptz_casts` | BOOLEAN | `false` | GLOBAL | Disable casting from timestamp to timestamptz. |
| `enable_macro_dependencies` | BOOLEAN | `false` | GLOBAL | Enables created MACROs to create dependencies on the referenced objects, such as tables. |
| `enable_view_dependencies` | BOOLEAN | `false` | GLOBAL | Enable created VIEWs to create dependencies on the referenced objects, such as tables. |
| `errors_as_json` | BOOLEAN | `false` | GLOBAL | Output error messages as structured JSON instead of as a raw string. |
| `ieee_floating_point_ops` | BOOLEAN | `true` | GLOBAL | Use IEEE 754 behavior for supported floating point operations, returning NAN/INF instead of errors/NULL. |
| `integer_division` | BOOLEAN | `false` | GLOBAL | Whether or not the / operator defaults to integer division, or to floating point division. |
| `match_recognize_max_states` | UBIGINT | `1000000` | GLOBAL | The maximum number of pattern states MATCH_RECOGNIZE explores for a single match, before it refuses the pattern (0 = no limit). A match is never refused below what matching the pattern without backtracking would take. |
| `max_execution_time` | BIGINT | `0` | GLOBAL | The maximum execution time per query in milliseconds (0 = no limit). |
| `max_expression_depth` | UBIGINT | `1000` | GLOBAL | The maximum expression depth limit in the parser. WARNING: increasing this setting and using very deep expressions might lead to stack overflow errors. |
| `order_by_non_integer_literal` | BOOLEAN | `false` | GLOBAL | Allow ordering by non-integer literals. Ordering by such literals has no effect. Enabling this relaxes the check to a silent no-op instead of a binder error. |
| `pivot_limit` | UBIGINT | `100000` | GLOBAL | The maximum number of pivot columns in a pivot statement. |
| `preserve_identifier_case` | VARCHAR | `preserve_case` | GLOBAL | How to fold non-quoted identifiers. 'preserve_case' keeps the case as written, 'lowercase' lowercases them, 'uppercase' uppercases them. |
| `scalar_subquery_error_on_multiple_rows` | BOOLEAN | `true` | GLOBAL | Deprecated setting. Throw an error when a scalar subquery returns more than one row. This will become the default behavior. When disabled, an arbitrary row is returned instead. |
| `schema` | VARCHAR | not set | LOCAL | Sets the default search schema. Equivalent to setting search_path to a single value. |
| `search_path` | VARCHAR | not set | LOCAL | Sets the default catalog search path as a comma-separated list of values. |
| `show_behavior` | VARCHAR | `AUTO` | GLOBAL | Configures how SHOW resolves a bare identifier. 'auto' describes a table if one exists, else it describes a setting (deprecated). 'table' always describes a table, and 'setting' always describes a setting. |
| `warnings_as_errors` | BOOLEAN | `false` | GLOBAL | Escalate all warnings to errors. |

## Optimizer and joins

The query optimizer and the choice of join and scan methods.

| Name | Type | Default | Scope | Description |
|---|---|---|---|---|
| `approximate_join_order_threshold` | UBIGINT | `12` | GLOBAL | The minimum number of tables in a join to determine the optimal join order approximately instead of exactly. |
| `asof_loop_join_threshold` | UBIGINT | `64` | GLOBAL | The maximum number of rows we need on the left side of an ASOF join to use a nested loop join. |
| `disabled_optimizers` | VARCHAR | empty | GLOBAL | Disable a specific, comma-separated set of optimizers. |
| `dynamic_or_filter_threshold` | UBIGINT | `50` | GLOBAL | The maximum amount of OR filters that are generated dynamically from a hash join. |
| `enable_optimizer` | BOOLEAN | `true` | GLOBAL | Whether the query optimizer is enabled. |
| `explain_output` | VARCHAR | `PHYSICAL_ONLY` | GLOBAL | Configure the output of EXPLAIN statements (ALL, OPTIMIZED_ONLY, PHYSICAL_ONLY). |
| `index_scan_max_count` | UBIGINT | `2048` | GLOBAL | The maximum index scan count sets a threshold for index scans. If fewer than MAX(index_scan_max_count, index_scan_percentage * total_row_count) rows match, we perform an index scan instead of a table scan. |
| `index_scan_percentage` | DOUBLE | `0.001` | GLOBAL | The index scan percentage sets a threshold for index scans. If fewer than MAX(index_scan_max_count, index_scan_percentage * total_row_count) rows match, we perform an index scan instead of a table scan. |
| `late_materialization_max_rows` | UBIGINT | `50` | GLOBAL | The maximum amount of rows in the LIMIT/SAMPLE operator for which we trigger late materialization. |
| `merge_join_threshold` | UBIGINT | `1000` | GLOBAL | The maximum number of rows on either table to choose a merge join. |
| `nested_loop_join_threshold` | UBIGINT | `5` | GLOBAL | The maximum number of rows on either table to choose a nested loop join. |
| `ordered_aggregate_threshold` | UBIGINT | `262144` | GLOBAL | The number of rows to accumulate before sorting. |
| `perfect_ht_threshold` | UBIGINT | `12` | GLOBAL | Threshold in bytes for when to use a perfect hash table. |
| `pivot_filter_threshold` | UBIGINT | `20` | GLOBAL | The threshold determining when a dedicated pivot operator switches from using filtered aggregates to LIST. |
| `prefer_range_joins` | BOOLEAN | `false` | GLOBAL | Force the use of range joins with mixed predicates. |
| `scalar_aggregate_merge_threshold` | UBIGINT | `0` | GLOBAL | The number of rows a table needs for sibling scalar aggregates over it to be computed in one pass. 0 computes them in one pass only over table functions such as read_parquet. |

## Profiling, progress and logging

Profiling output, the progress bar and the log.

| Name | Type | Default | Scope | Description |
|---|---|---|---|---|
| `disabled_log_types` | VARCHAR | empty | GLOBAL | Sets the list of disabled log types. |
| `enable_logging` | BOOLEAN | `0` | GLOBAL | Enables the logger. |
| `enable_profiling` | VARCHAR | not set | LOCAL | Enables profiling and sets the output format, which can be JSON, QUERY_TREE, or QUERY_TREE_OPTIMIZER. |
| `enable_progress_bar` | BOOLEAN | `false` | LOCAL | Enables the progress bar, which prints progress to the terminal during long queries. |
| `enable_progress_bar_print` | BOOLEAN | `true` | LOCAL | Controls the printing of the progress bar and requires 'enable_progress_bar' to be true. |
| `enabled_log_types` | VARCHAR | empty | GLOBAL | Sets the list of enabled log types. |
| `log_query_path` | VARCHAR | empty | GLOBAL | Specifies the path to which queries should be logged. The default is NULL, meaning queries are not logged. |
| `logging_level` | VARCHAR | `INFO` | GLOBAL | Determines which 'severity' of log messages will be logged. |
| `logging_mode` | VARCHAR | `LEVEL_ONLY` | GLOBAL | Determines which types of log messages are logged. |
| `logging_storage` | VARCHAR | `memory` | GLOBAL | Set the logging storage, options are 'memory', 'stdout', 'file', '&lt;custom&gt;'. |
| `pintaildb_api` | VARCHAR | the interface that opened the database | GLOBAL | Specifies which client API/binding opened the database connection, e.g. cpp, capi, cli. The value gets folded into the HTTP User-Agent string PintailDB sends on any HTTP request. |
| `profiling_coverage` | VARCHAR | `SELECT` | LOCAL | The profiling coverage, either SELECT (only SELECT queries) or ALL (all queries are profiled). |
| `profiling_output`, `profile_output` | VARCHAR | empty | LOCAL | The file to which profiler output is written. When empty, the output is printed to the terminal. |
| `profiling_renderer_settings` | MAP(VARCHAR, VARCHAR) | `{}` | LOCAL | A map of settings passed to the renderer of the profiler output, e.g. {'max_extra_lines': 100}. Settings not recognized by the active renderer are ignored. |
| `progress_bar_time` | BIGINT | `2000` | LOCAL | Configures how long (in milliseconds) a query needs to take before we start printing a progress bar. |
| `tracked_metrics` | VARCHAR[] | `[*]` | LOCAL | A list of metric glob patterns to enable for collection, e.g. ['query.*', 'optimizer.*']. |
