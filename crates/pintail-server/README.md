# pintail-server

`pintail-server` runs PintailDB as a network service: one process serves its databases to many clients over the
Postgres wire protocol (`psql`, Postgres drivers, BI tools) and, when configured, over Arrow Flight SQL (ADBC,
pyarrow, Polars). It adds TLS, password and token logins, per-database storage quotas, query cancel, health checks,
Prometheus metrics, an audit log and scheduled backups. It is a library plus the `pintail-server` binary, and uses
the engine only through the public API of `pintail`; no other crate depends on it.

## Files

### Binary and server core

| File | What it does |
|---|---|
| `src/main.rs` | The `pintail-server` binary: `serve` loads the configuration, starts the listeners and handles SIGHUP (reload users, reopen the audit log) and shutdown signals; also the `healthcheck` and `hash-password` commands. |
| `src/lib.rs` | `Server`: opens the databases, accepts Postgres clients (`serve`), checks logins, keeps the sessions, answers readiness and metrics (`readiness`, `render_metrics`), reloads users (`reload_users`) and shuts down gracefully (`shutdown`); `hash_password` makes a SCRAM salted password. |
| `src/config.rs` | `Config`: the TOML configuration (listen address, `data_dir`, `[[databases]]`, `[[users]]`, `[tls]`, `[http]`, `[flight]`, `[backup]`, `[audit]`, `[oidc]`, `[log]`, `[limits]`, S3 settings and per-database tenants). |
| `src/session.rs` | `Session`: one Postgres client's connection, the simple and extended query protocols on it (`Parser`, `Statement`), its cancel key, and statement logging. |
| `src/compat.rs` | What Postgres clients query that the engine lacks: `setup` makes per-session TEMP macros for `pg_catalog` functions and tables, and `translate` rewrites statements and handles `SET` / `SHOW` of client settings. |
| `src/encode.rs` | Types, rows and errors on the Postgres wire: `pg_type`, `fields`, `rows` (from typed vectors), `parameters`, and `error` with its SQLSTATE (`sqlstate`). |
| `src/pgtypes.rs` | Values in Postgres text and binary formats: dates, times, timestamps, intervals, numerics and UUIDs (`Cell`, `numeric_text`). |
| `src/tls.rs` | `acceptor`: a rustls acceptor from the `[tls]` certificate chain and key. |

### Logins and limits

| File | What it does |
|---|---|
| `src/oidc.rs` | Token logins (`[oidc]`): `Verifier` checks a JWT's asymmetric signature against the provider's JWKS, its issuer, audience and expiry, and takes the user name from a claim. |
| `src/lockout.rs` | `Lockout`: refuses logins from a client address after too many failures in a time window, over both protocols. |
| `src/quota.rs` | `Quota`: measures each database's size on a schedule (`measure_forever`) and refuses statements that could grow it past `max_database_size` with SQLSTATE `53100`. |

### Arrow Flight SQL

| File | What it does |
|---|---|
| `src/flight.rs` | The Flight SQL service (`[flight]`): handshake login with a bearer token, `FlightSession`s with idle timeout, queries and prepared statements streamed as Arrow record batches, catalog commands and ingest; `serve` runs it. |
| `src/flight_service.rs` | `Service`: wraps the Flight SQL service to answer `GetSchema` and `PollFlightInfo` as well. |
| `src/flight_session_options.rs` | The session actions `SetSessionOptions`, `GetSessionOptions` (current catalog and schema) and `CloseSession`, with their protobuf messages. |
| `src/flight_catalog.rs` | Key and type metadata: `primary_keys`, `foreign_keys` (`GetImportedKeys`, `GetExportedKeys`, `GetCrossReference`) and `xdbc_type_info`. |
| `src/flight_sql_info.rs` | `sql_info`: what `GetSqlInfo` answers about the server and its SQL, with keywords and functions read from the engine. |

### Operations

| File | What it does |
|---|---|
| `src/http.rs` | The operations listener (`[http]`): `GET /healthz`, `GET /readyz` and `GET /metrics`. |
| `src/metrics.rs` | `Metrics`: counters of sessions, queries and their outcomes and durations, rows and bytes, rendered for Prometheus. |
| `src/audit.rs` | `AuditLog` (`[audit]`): a JSON-lines file of logins, refusals, session ends and each statement's SQL and outcome, reopened on SIGHUP. |
| `src/backup.rs` | Scheduled backups (`[backup]`): `run_backups` copies each changed database with `COPY FROM DATABASE` into a timestamped file and keeps the newest `keep`. |

### Configuration examples

| File | What it does |
|---|---|
| `pintail-server.example.toml` | A commented example configuration: listen address, data folder, TLS, limits, the HTTP and Flight listeners, logging and users, with backups, the audit log, token logins and remote databases as commented-out sections. |
| `docker/pintail-server.toml` | The configuration of the container image, listening on every address with databases in `/var/lib/pintail`. |
| `docker/README.md` | How to build and run the container image. |
