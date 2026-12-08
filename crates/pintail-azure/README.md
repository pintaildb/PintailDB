# pintail-azure

`pintail-azure` holds the Azure file systems of PintailDB: `AzureBlobFileSystem` for Blob Storage (`az://`,
`azure://`) and `AzureDfsFileSystem` for ADLS Gen2 (`abfss://`, `abfs://`). It is a port of the C++ baseline's azure
extension (the commit `cpp-baseline/.github/config/extensions/azure.cmake` pins), with one big difference: the C++
extension links the Azure SDK for C++, while this crate writes the Blob and DFS REST calls, Shared Key signing, SAS
tokens and Microsoft Entra ID token requests itself. It sits beside [`pintail-httpfs`](../pintail-httpfs/README.md),
whose HTTP client (retries, timeouts, TLS) sends every request, and on `pintail-common` (the file system traits and
the metadata cache). [`pintail-main`](../pintail-main/README.md) registers both file systems in every new database
behind the default cargo feature `azure`, and holds the `azure` secret type (`src/secret/azure_secrets.rs`). The work
is "Done, phase 376" in [`docs/OBJECT_STORAGE_DESIGN.md`](../../docs/OBJECT_STORAGE_DESIGN.md).

## At a glance

| | |
|---|---|
| Lines of Rust | 3,728 (`find src -name '*.rs' \| xargs cat \| wc -l`), with the unit tests and the test server |
| Entry points | `AzureBlobFileSystem`, `AzureDfsFileSystem` (both `impl FileSystem`), `SETTINGS` and `setting_default`, `account::connect_blob` / `connect_dfs`, `rest::send` |
| C++ ported | the azure extension: `src/azure_extension.cpp`, `azure_filesystem.cpp`, `azure_blob_filesystem.cpp`, `azure_dfs_filesystem.cpp`, `azure_storage_account_client.cpp`, `azure_parsed_url.cpp`, `azure_secret.cpp` (in `pintail-main`); and the parts of the Azure SDK it uses (connection strings, `SharedKeyPolicy`, the identity credentials) |
| Cargo feature | `test-server`: a mock Azure account, for this crate's tests and for `crates/pintail/tests/azure.rs` |

## Using it

The file systems and the `azure` secret type are built in. `LOAD azure` (or `INSTALL azure`) succeeds, and
`LOAD azure` or the first `SET` of an `azure_*` setting adds the settings.

Paths are `az://<container>/<path>` or `azure://...` for Blob Storage, and `abfss://<container>@<account>.dfs.core.windows.net/<path>`
for ADLS Gen2. Fully qualified forms name the account: `azure://<account>.blob.core.windows.net/<container>/<path>`.

```sql
-- a connection string (account key, or a SAS token)
CREATE SECRET a (TYPE azure, CONNECTION_STRING 'DefaultEndpointsProtocol=https;AccountName=acc;AccountKey=...');
SELECT count(*) FROM 'az://container/data/*.parquet';
COPY (SELECT * FROM t) TO 'az://container/out/t.parquet';

-- an account read anonymously (public containers)
CREATE SECRET p (TYPE azure, PROVIDER config, ACCOUNT_NAME 'acc');

-- Microsoft Entra ID tokens
CREATE SECRET c (TYPE azure, PROVIDER credential_chain, CHAIN 'cli;env', ACCOUNT_NAME 'acc');
CREATE SECRET s (TYPE azure, PROVIDER service_principal, TENANT_ID 't', CLIENT_ID 'c', CLIENT_SECRET '...',
                 ACCOUNT_NAME 'acc');
CREATE SECRET m (TYPE azure, PROVIDER managed_identity, CLIENT_ID 'c', ACCOUNT_NAME 'acc');
CREATE SECRET k (TYPE azure, PROVIDER access_token, ACCESS_TOKEN '...', ACCOUNT_NAME 'acc');
SELECT * FROM 'abfss://fs@acc.dfs.core.windows.net/dir/file.csv';

-- without a secret: the settings
SET azure_storage_connection_string = '...';
SET azure_account_name = 'acc'; SET azure_credential_chain = 'default';
```

The providers and their options (`PROVIDERS` in `pintail-main`'s `secret/azure_secrets.rs`):

| Provider | Options | Credential |
|---|---|---|
| `config` (default) | `CONNECTION_STRING` | the account key or SAS token of the connection string; anonymous without one |
| `credential_chain` | `CHAIN` (`cli`, `workload_identity`, `managed_identity`, `env`, `default`, separated by `;`) | the first source that gives a token |
| `managed_identity` | one of `CLIENT_ID`, `OBJECT_ID`, `RESOURCE_ID` | App Service's endpoint, else the machine's IMDS |
| `service_principal` | `TENANT_ID`, `CLIENT_ID`, and `CLIENT_SECRET` or `CLIENT_CERTIFICATE_PATH` | Entra ID's client credentials grant |
| `access_token` | `ACCESS_TOKEN` | the token as given, never refreshed |

Every provider also takes `ACCOUNT_NAME`, `ENDPOINT`, `HTTP_PROXY`, `PROXY_USER_NAME` and `PROXY_PASSWORD`.
Without `SCOPE`, a secret covers `azure://`, `az://`, `abfss://` and `abfs://`. Secret values (connection strings,
client secrets, certificate paths, tokens) are redacted in `pintaildb_secrets()`.

The 18 settings (`SETTINGS` in `src/lib.rs`, with the C++ defaults): `azure_storage_connection_string`,
`azure_account_name`, `azure_credential_chain`, `azure_endpoint` (`blob.core.windows.net`), `azure_http_stats`,
`azure_http_logging`, `azure_http_logging_redact_query_params`, `azure_http_logging_redact_headers`,
`azure_context_caching`, `azure_transport_option_type`, `azure_read_transfer_concurrency` (5),
`azure_read_transfer_chunk_size` (8 MiB), `azure_read_buffer_size`, `azure_write_block_size` (8 MiB),
`azure_write_staged_blocks_per_commit` (0: commit only on close), `azure_http_proxy` (starts from `HTTP_PROXY`),
`azure_proxy_user_name` and `azure_proxy_password`.

## Layout

| File | What it holds |
|---|---|
| [`src/lib.rs`](src/lib.rs) | `Setting`, `SETTINGS`, `setting_default`; `Options` (`AzureOptions`) read from the opener; `Properties`; the read handle shared by both file systems (chunked, concurrent range GETs); errors; `segments_match` for globs |
| [`src/url.rs`](src/url.rs) | `ParsedUrl` and `parse_url` (`AzureParsedUrl`): short and fully qualified paths; `BLOB_PREFIXES`, `DFS_PREFIXES` |
| [`src/account.rs`](src/account.rs) | `Account` (service URL and credential) for a path: the best `azure` secret by provider, else the settings; connection strings; the transport check and proxy refusal; `default_secret_scope` |
| [`src/credentials.rs`](src/credentials.rs) | `Credential` (Shared Key, SAS, bearer token, anonymous); `TokenSource` and its sources: `StaticToken`, `ClientSecret`, `ClientCertificate` (RS256 JWT), `WorkloadIdentity`, `ManagedIdentity`, `Environment`, `AzureCli`, `Chain`, `default_credential`, `chain_credential`; `CachedToken` |
| [`src/rest.rs`](src/rest.rs) | one signed request: `API_VERSION`, path and query encoding, the Shared Key string to sign, `send`, `StorageError` / `RequestFailure` |
| [`src/blob.rs`](src/blob.rs) | `AzureBlobFileSystem`: properties, `List Blobs` globs, block-blob writes (`Put Block`, `Put Block List`), delete, existence checks |
| [`src/dfs.rs`](src/dfs.rs) | `AzureDfsFileSystem`: properties, `List Paths` walks, writes by append and flush, delete |
| [`src/xml.rs`](src/xml.rs) | Blob Storage's listing and error XML, and the block list body |
| [`src/test_server.rs`](src/test_server.rs) | `TestServer` (feature `test-server`): a path-style account like Azurite's, with Blob and DFS calls, Entra ID's token endpoint and a managed identity endpoint |

## Key types and APIs

- `AzureBlobFileSystem` and `AzureDfsFileSystem`: unit structs implementing
  `pintail_common::file_system::FileSystem` (open for reading or writing, glob, stats, `file_exists`,
  `directory_exists`, `remove_file`).
- `account::Account { url, credential, params }`: where requests go and what signs them, from
  `connect_blob(opener, path, parsed)` or `connect_dfs`.
- `credentials::TokenSource`: anything that gives an `AccessToken` (a token and its expiry). `CachedToken::shared`
  keeps one per source description (a SHA-256 fingerprint where a secret is involved) across queries.
- `rest::send(method, url, headers, body, credential, params)`: signs and sends one request through
  `pintail_httpfs::client`, and turns a failure into `RequestFailure::Storage(StorageError)` (Azure's code and
  message, from `x-ms-error-code`, XML or JSON) or a transport error.

## How it works

**Choosing the account.** For each path the file system looks up the best `azure` secret. By its provider it
builds a `Credential` and the account URL (from `ACCOUNT_NAME` and `ENDPOINT`, the connection string, or the
account the path names; a connection string for another account is an error). With no secret, Blob Storage uses
`azure_storage_connection_string` if it matches the path's account, else `azure_account_name` and `azure_endpoint`,
signed by `azure_credential_chain` or anonymous; ADLS Gen2 without a secret needs a fully qualified path and reads
anonymously. Tokens are asked for at the first request, not when the account is built, and are kept until five
minutes before they expire.

**Requests.** Every request carries `x-ms-version` (`2023-11-03`) and `x-ms-date`, and is signed with Shared Key
(HMAC-SHA256 of the canonical string), a SAS token in the query, or `Authorization: Bearer`. A bearer token goes only
over TLS or to a loopback host.

**Reading.** A file opens with its properties (HEAD) unless the metadata cache has them, and is read in range GETs
of at most `azure_read_transfer_chunk_size` bytes, up to `azure_read_transfer_concurrency` at once. A glob lists
from the pattern's prefix up to its first wildcard, page by page, matches names a segment at a time, and puts what
the listing says into the metadata cache. On ADLS Gen2 a glob walks the directories the pattern's segments match,
and `**` is taken only at the end, as in C++. A path that is a "directory" (a prefix of blob names, or a DFS
directory) reads as a directory.

**Writing.** A blob is written as a block blob: every `azure_write_block_size` bytes become a staged block, and
closing the file commits the list (and every `azure_write_staged_blocks_per_commit` blocks, where that is set). A DFS
file is created (`PUT ?resource=file`), appended to in blocks of `azure_write_block_size` (`PATCH ?action=append`)
and flushed (`PATCH ?action=flush`) on close, and every `azure_write_staged_blocks_per_commit` blocks where set.

## Status and gaps

From [`docs/REMAINING_WORK.md`](../../docs/REMAINING_WORK.md) item 51 and the crate comments. Not done:

- HTTP proxies: `azure_http_proxy` or a secret's `HTTP_PROXY` gives a "not supported yet" error, as the shared
  client has no proxy support. The `test/sql/proxy` files (which need squid) are not run.
- `Azure HTTP Stats` in EXPLAIN ANALYZE (`azure_http_stats`) and HTTP logging (`azure_http_logging*`).
- `azure_read_buffer_size` and `azure_context_caching` are accepted and do nothing: reads are positional, and no
  client is kept between queries (the metadata cache still spares HEADs).
- `INSTALL 'az://...'` is not ported; PintailDB has its own extension system.
- Differences that give the same answers: abfss reads and HEADs go to the DFS endpoint, where the SDK uses the blob
  endpoint; a bearer token may go over plain HTTP to a loopback host (the SDK refuses).
- abfss is tested only against the mock (Azurite has no DFS endpoint); the C++ `test/sql/cloud` files need a real
  account and were not run.

## Testing

Unit tests (14) run with:

```
cargo test -p pintail-azure --lib -j 2
```

They cover path and query encoding, the Shared Key string to sign, errors from XML, JSON and headers, token
responses, credential chains, PEM blocks, connection strings, short and fully qualified URLs, bad URLs, segment
matching, ETags and dates, Blob and DFS listings, and block ids.

[`../pintail/tests/azure.rs`](../pintail/tests/azure.rs) runs SQL against `pintail_azure::test_server`, a mock
account that checks every Shared Key signature and bearer token:

```
cargo test -p pintail --test azure -j 2
```

It covers reads and globs over paged listings, the settings, secrets choosing the credentials (scopes, fully
qualified URLs, anonymous public containers) and their `secret_string`, block writes, ADLS Gen2 reads and writes,
tokens of a service principal and a managed identity, and the C++ error texts.

[`tools/azurite/run.sh`](../../tools/azurite/run.sh) runs the azure extension's own sqllogictest files against
Azurite on `127.0.0.1:28000`: `tools/azurite/run.sh <azure extension checkout> [test file ...]`. Its header says how
to start Azurite. `azure_secret`, `azure_glob`, `azure_writes` and `azure_scope_and_full_path` pass; `azure`,
`azure_etag`, `azure_vfs_ops` and `http` fail on one statement each, for the gaps above.
