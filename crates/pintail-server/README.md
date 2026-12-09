# pintail-server

`pintail-server` runs PintailDB as a network service: one process serves its databases to many clients over the
Postgres wire protocol (`psql`, Postgres drivers, BI tools) and, if configured, over Arrow Flight SQL (ADBC, pyarrow,
Polars), with TLS, password and token logins, per-database quotas, cancel, health checks, metrics, an audit log and
scheduled backups. It is a library plus the `pintail-server` binary. It sits at the top of the stack and uses the
engine only through the public Rust API in [`pintail`](../pintail/README.md) (`Database`, `Connection`,
`InterruptHandle`, `query_stream`, `chunk_batch`, `arrow_chunks`, ...), never `pintail-core` directly. The network
dependencies (`tokio`, `pgwire`, `tonic`, `arrow-flight`, `tokio-rustls`, `hyper`) are used only in this crate. No
other crate depends on it. The design and its history are in
[`docs/PINTAIL_SERVER_DESIGN.md`](../../docs/PINTAIL_SERVER_DESIGN.md).

## At a glance

| | |
|---|---|
| Lines of Rust | 10,439 (`find src -name '*.rs' \| xargs cat \| wc -l`) |
| Binary | `pintail-server` (`[[bin]]` in [`Cargo.toml`](Cargo.toml), from [`src/main.rs`](src/main.rs)); the library is `pintail_server` |
| Entry points | `main.rs` subcommands `serve`, `healthcheck`, `hash-password`; `Server::new`, `Server::serve` (Postgres), `flight::serve`, `http::serve`, `Server::shutdown`, `Config::load` |
| C++ ported | none: the C++ baseline has no server. Only the Postgres catalog shims (`compat.rs`) answer what Postgres clients expect |

## Building and using

```
cargo build --release -p pintail-server
echo 'the password' | ./target/release/pintail-server hash-password alice --database sales
./target/release/pintail-server serve --config pintail-server.toml
psql "host=localhost port=5433 user=alice dbname=sales sslmode=require"
```

- `serve --config FILE` serves the databases the TOML file describes. It refuses to start without `[[users]]`, and
  without `[tls]` unless `plaintext = true`.
- `hash-password NAME [--database DB ...]` reads a password from stdin and prints a `[[users]]` entry with its
  SCRAM-SHA-256 salt and salted password (4096 iterations); without `--database` the user may open every database
  (`"*"`).
- `healthcheck [--config FILE | --address ADDR]` asks `/readyz` of a running server's HTTP listener and exits 0 when
  it is ready (for container health checks; the default address is `127.0.0.1:9187`).

The configuration is documented line by line in [`pintail-server.example.toml`](pintail-server.example.toml). Its
sections: top-level `listen` (default `127.0.0.1:5433`), `data_dir` (database `sales` is `<data_dir>/sales.db`;
without it every database is in memory), `external_access`, `plaintext`, `shutdown_grace_ms`; `[tls]`, `[limits]`,
`[http]`, `[flight]`, `[log]`, `[backup]`, `[audit]`, `[oidc]`, `[[databases]]` (a database at its own path, local
or remote and read-only), `[s3]` (how remote databases are reached), `[tenants.<database>]` and `[[users]]`. The
client picks its database with the `database` of its Postgres startup message, or the `database` header in Flight.

Signals: SIGTERM or Ctrl-C stops the server (a second one stops it at once); SIGHUP reopens the audit file and
reloads `[[users]]` (other sections need a restart).

A Docker image is built from the repository root with the [`Dockerfile`](../../Dockerfile); see
[`docker/README.md`](docker/README.md) for running it.

## Layout

| File | What it holds |
|---|---|
| [`src/main.rs`](src/main.rs) | the CLI (clap): `serve` (listeners, signals, shutdown), `healthcheck`, `hash-password`; logging setup |
| [`src/lib.rs`](src/lib.rs) | `Server`: open databases and their settings, limits and quotas, users and their reload, the Postgres listener and its pgwire handlers (startup and auth, cancel), metrics rendering, readiness, `shutdown`; `hash_password` |
| [`src/config.rs`](src/config.rs) | `Config` and its sections (`Tls`, `Limits`, `Http`, `Flight`, `Log`, `Backup`, `Audit`, `Oidc`, `Tenant`, `DatabaseEntry`, `S3`, `User`), `Config::load` and `Config::check` |
| [`src/session.rs`](src/session.rs) | `Session`: one Postgres client, its `Connection`, the simple and extended query protocols, its cancel key, per-statement logging |
| [`src/encode.rs`](src/encode.rs) | engine types to Postgres types (`pg_type`), rows and errors as the wire protocol carries them |
| [`src/pgtypes.rs`](src/pgtypes.rs) | Postgres text and binary formats of dates, times, timestamps, intervals, numerics and UUIDs |
| [`src/compat.rs`](src/compat.rs) | catalog functions and table macros Postgres clients query (`SETUP`), and `translate`, which rewrites their statements and answers `SET` / `SHOW` of Postgres-only settings |
| [`src/flight.rs`](src/flight.rs) | the Arrow Flight SQL service: handshake and sessions, queries, updates, prepared statements, transactions, cancel, ingest, metadata |
| [`src/flight_service.rs`](src/flight_service.rs) | the outer Flight service: `GetSchema` and `PollFlightInfo`, everything else passed to the Flight SQL service |
| [`src/flight_session_options.rs`](src/flight_session_options.rs) | `SetSessionOptions`, `GetSessionOptions`, `CloseSession` (their messages written out with prost) |
| [`src/flight_sql_info.rs`](src/flight_sql_info.rs) | what `GetSqlInfo` answers |
| [`src/flight_catalog.rs`](src/flight_catalog.rs) | primary and foreign keys, and `GetXdbcTypeInfo` |
| [`src/oidc.rs`](src/oidc.rs) | token logins: JWT checks with `ring`, keys from a JWKS file or fetched from `jwks_uri` |
| [`src/lockout.rs`](src/lockout.rs) | refusing logins from an address with too many failures |
| [`src/quota.rs`](src/quota.rs) | the storage quota of a database (`max_database_size`) |
| [`src/audit.rs`](src/audit.rs) | the audit log (JSON lines) |
| [`src/backup.rs`](src/backup.rs) | scheduled backups |
| [`src/metrics.rs`](src/metrics.rs) | the Prometheus counters, gauges and histogram |
| [`src/http.rs`](src/http.rs) | the operations listener: `GET /healthz`, `/readyz`, `/metrics` |
| [`src/tls.rs`](src/tls.rs) | the rustls acceptor of `[tls]` |

## Key types and APIs

- `Config` (`config.rs`): `Config::load(path)` reads and checks a TOML file.
- `Server` (`lib.rs`): `Server::new(config) -> Arc<Server>` reads the TLS files and opens the audit file;
  `serve(listener)` serves Postgres clients; `reload_users`, `reopen_audit`, `readiness`, `render_metrics`,
  `session_count` and `shutdown(grace) -> Shutdown` (sessions closed, databases checkpointed, errors).
- `flight::serve(server, listener)` and `http::serve(server, listener)` serve the other two listeners with the same
  `Server`.
- `hash_password(password) -> (salt, salted_password)`.
- `Session` (`session.rs`): the per-client state; `Who` names a session in logs, the audit file and quota checks.

## How it works

**Threads.** The network side is async (tokio); the engine is not. Each session owns one `pintail::Connection`,
used only on blocking threads (`spawn_blocking`); the tokio task gets the results through a bounded channel, so a
slow client makes the query wait instead of buffering. A query's rows stream to the client while it runs
(`Connection::query_stream`). The engine keeps its own thread pool for each query.

**Databases.** Each database is opened once, on first use, and shared by every session that uses it: from
`[[databases]]` (local, or remote with the `[s3]` keys), `<data_dir>/<name>.db`, or in memory. As it opens, the
server sets its limits as global settings (`max_execution_time`, `memory_limit`, `threads`) and, unless
`external_access = true`, turns off `enable_external_access`, allows only a few session settings, and sets
`lock_configuration`, so a client can neither reach the server's files nor lift a limit. `allow_remote_paths = false`
disables the HTTP and S3 file systems for statements.

**Postgres protocol.** pgwire runs the protocol. A user with a password logs in with SCRAM-SHA-256; a user without
one logs in with a JWT, as a cleartext password or with SASL `OAUTHBEARER` (`[oidc] postgres_auth`). A simple query
runs its statements one by one, streaming the last one's rows; the extended protocol prepares with
`Connection::prepare` and binds parameters, text or binary. `compat.rs` makes the `pg_catalog` functions and tables
`psql`, pgjdbc, SQLAlchemy and DBeaver query available, and answers their Postgres-only `SET` / `SHOW`. Common types
go out as their Postgres types (booleans, integers, floats, text, bytea, date/time types, intervals, numerics, UUIDs);
nested and other types go as `text`. A cancel request finds the session by its process id and key and interrupts its
query through its `InterruptHandle`.

**Arrow Flight SQL** (`[flight]`, on tonic with the `[tls]` certificate). The handshake takes Basic credentials (or a
JWT) and returns a bearer token for the session. Query results are record batches converted from the typed vectors
(`pintail::chunk_batch`), optionally compressed with `lz4` or `zstd`; ingest and parameters are read into typed
vectors (`pintail::arrow_chunks`). Statements that return no rows run at `GetFlightInfo`; queries run when their
ticket is read.

**Limits.** Semaphores cap sessions (`max_connections`, Postgres SQLSTATE `53300`) and running queries
(`max_running_queries`, waiting up to `queue_timeout_ms`, then `53000`), server-wide and per `[tenants.<database>]`.
A storage quota refuses writes with `53100` while a database is over it. Failed logins per client address are limited
over both protocols.

**Operations.** Logs go to stderr as text or JSON (`[log]`), a line per statement without its SQL or values. The
audit file has logins, statements with their SQL, session ends and user reloads. `/metrics` reports sessions,
queries, durations, result rows and bytes, refusals, backups, remote I/O and per-database memory (`pintail_*`
names). Shutdown stops new clients, waits `shutdown_grace_ms`, interrupts what is left, then checkpoints and closes
every database.

## Status and gaps

From [`docs/PINTAIL_SERVER_DESIGN.md`](../../docs/PINTAIL_SERVER_DESIGN.md) §11. Phases 1 (Postgres protocol), 2
(Flight SQL) and 3 (tokens, audit, quotas) are built and checked, and remote read-only databases are served
(§9, [`docs/OBJECT_STORAGE_DESIGN.md`](../../docs/OBJECT_STORAGE_DESIGN.md)).

Not done:
- `memory_limit` is set per database but the engine does not enforce it, so the "50 concurrent clients within the
  memory limit" criterion of phase 1, and the memory part of the tenant quotas, wait for the engine's memory
  accounting (§7, §10 item 6).
- No savepoints (the engine has none).
- Only `[[users]]` is reloaded on SIGHUP; other configuration changes need a restart.
- Queries over HTTP + JSON are not offered; the HTTP listener serves only health and metrics.
- Replication, high availability, more than one writer process per file, and distributed queries are out of scope.

## Testing

```
cargo test -p pintail-server
```

- Unit tests (47) in `src/`: configuration parsing and checks (`config.rs`), Postgres value formats (`pgtypes.rs`,
  `encode.rs`), statement rewrites (`compat.rs`), JWT checks (`oidc.rs`), the lockout, quota, audit, metrics, backup,
  SQL info, session options and key metadata.
- [`tests/postgres_clients.rs`](tests/postgres_clients.rs) (45): `tokio-postgres` against an in-process server:
  logins, simple and extended queries, binary types, streamed results and `max_rows`, cancel, the file sandbox, TLS,
  timeouts, connection and query limits, health and metrics, shutdown and the binary's SIGTERM and SIGHUP, the
  catalog queries of real clients ([`tests/catalog_queries.sql`](tests/catalog_queries.sql)), logs, backups, the
  audit log, tenant and storage quotas, JWT and `OAUTHBEARER` logins, user reloads, lockout, a remote database.
- [`tests/flight_sql.rs`](tests/flight_sql.rs) (29): arrow-flight's `FlightSqlServiceClient` against an in-process
  server: queries and updates, logins and sessions, TLS, prepared statements, metadata, transactions, cancel, ingest,
  compression, TPC-H matching the engine's own batches, audit, quotas, JWT logins and key rotation, lockout.
- [`tests/real_provider.rs`](tests/real_provider.rs) (1, ignored): run by `tools/oidc_acceptance/run.sh`.

The tests use the throwaway certificates in [`tests/tls/`](tests/tls/README.md) and, for the remote database,
the S3 test server of `pintail-httpfs`.

Acceptance scripts, not part of `cargo test` (they need release builds and outside tools):
- [`tools/server_acceptance/run.sh`](../../tools/server_acceptance/run.sh) `<TPC-H db> <C++ baseline checkout> [memory_limit]`:
  psql over TLS runs TPC-H Q1–Q22 byte for byte like the CLI, Ctrl-C cancels, 50 clients at once with their peak memory.
- [`tools/flight_acceptance/run.sh`](../../tools/flight_acceptance/run.sh) `<python> [sf]`: the ADBC Flight SQL driver
  and pyarrow.flight over TLS with zstd (needs `pyarrow` and `adbc-driver-flightsql`).
- [`tools/oidc_acceptance/run.sh`](../../tools/oidc_acceptance/run.sh) `[keycloak image]`: token logins against
  Keycloak in Docker, over psql and Flight SQL.

## Notes for contributors

- No `unsafe` here: the server is not on the project's list of crates that may have it.
- Use only the `pintail` API. If the server needs something the API lacks, add it to `pintail` (or `pintail-main`)
  first, as a general hook.
- Never log SQL text, parameter values or error messages to stderr; they belong only in the audit file (SQL text,
  never parameter values).
- `cargo clippy --workspace --all-targets -- -D warnings` is the CI gate.
