# pintail-main

The client layer of PintailDB: database instances and client contexts that run SQL text statement by statement
through the parser, binder, planner and executor. Besides running queries it owns the settings, secrets,
EXPLAIN output, triggers, `EXPORT` / `IMPORT DATABASE`, logging and the TPC data generator statements. It uses
`pintail-common`, `pintail-parser`, `pintail-core` and `pintail-ext-host` (for `LOAD 'file.pintail_extension'`,
and to register the linked-in extensions built on the SDK), plus the optional extension crates behind features;
the public `pintail` crate is built on it.

## Files

| File | What it does |
|---|---|
| `src/lib.rs` | `DatabaseInstance` (open in memory, from a file or remote, `AttachOptions`), `ClientContext` (`query`, `prepare`, `execute_prepared`, `query_stream`), `MaterializedQueryResult`, `PreparedStatementData` and `TableDescription`. |
| `src/dml_cte.rs` | INSERT, UPDATE, DELETE, MERGE and COPY as CTE bodies of a top-level query: each runs first, in the query's transaction, and its rows are read as a table of that name. |
| `src/explain.rs` | EXPLAIN output: plans become `ExplainNode` trees rendered as text boxes, JSON or the HTML page. |
| `src/export.rs` | `EXPORT DATABASE` (a COPY of each table plus `schema.sql` and `load.sql`) and `IMPORT DATABASE`. |
| `src/external_resources.rs` | External resources: `ExternalResourceType` registry, the managed `ExternalResource`s, their lifecycle callbacks and table functions. |
| `src/html_template.html` | The HTML page that `explain.rs` fills with a plan's JSON. |
| `src/logging.rs` | Per-statement loggers, the query log, logging settings, and `enable_logging`, `disable_logging` and `truncate_pintaildb_logs`. |
| `src/settings.rs` | Configuration options (`SET`, `RESET`, `PRAGMA x = y`): `SettingDefinition`, global and session `SettingValues`, `find_setting`, `lookup_setting`, `set_variable` and extension options. |
| `src/settings_table.rs` | The generated `SETTINGS` table: name, aliases, input type, scope and default of every setting. |
| `src/statement_type.rs` | `StatementType`, `StatementReturnType` and `StatementProperties`: what kind of statement a result or prepared statement came from and what it returns. |
| `src/text_tree_renderer.rs` | `TextTreeRenderer`: draws EXPLAIN plans as boxes, children stacked below and to the right. |
| `src/tpc.rs` | `CALL dbgen(...)` / `CALL dsdgen(...)`, which create and fill the TPC-H and TPC-DS tables, and `PRAGMA tpch(n)` / `PRAGMA tpcds(n)`. |
| `src/triggers.rs` | CREATE and DROP TRIGGER, and running trigger bodies before and after INSERT, UPDATE and DELETE with transition tables. |

### `src/secret/`

| File | What it does |
|---|---|
| `src/secret/mod.rs` | `SecretManager`: secret types, providers and the `memory`, `local_file` and `connection` storages; lookup by longest matching scope (`SecretEntry`, `SecretSettings`). |
| `src/secret/key_value.rs` | `KeyValueSecret`: scope, type, provider, name and redacted key-value map, with serialization and display (`SecretPersistType`, `SecretDisplayType`). |
| `src/secret/default_secrets.rs` | `SecretType`, `CreateSecretFunction`, `CreateSecretInput`, and the built-in `http` type with its `config` and `env` providers. |
| `src/secret/s3_secrets.rs` | The `s3`, `r2`, `gcs` and `aws` secret types with the `config` provider (feature `httpfs`). |
| `src/secret/aws_secrets.rs` | The `credential_chain` and `none` providers and the `aws_default` storage `LOAD aws` adds (feature `aws`). |
| `src/secret/azure_secrets.rs` | The `azure` secret type and its providers (feature `azure`). |
| `src/secret/statements.rs` | `CREATE SECRET`, `DROP SECRET` and the rows the secret table functions read (`BoundCreateSecret`, `SecretView`). |
| `tests/extension_load.rs` | Loads the demo extension (`extensions/demo`) from a `.pintail_extension` file and calls each kind of function it adds; checks that bad files are refused before any of their code runs and that a panic is a query error. |
