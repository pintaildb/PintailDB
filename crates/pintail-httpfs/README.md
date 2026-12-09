# pintail-httpfs

`pintail-httpfs` holds the remote file systems of PintailDB: `HttpFileSystem` reads `http://` and `https://`
files, and `S3FileSystem` reads and writes `s3://`, `s3a://`, `s3n://`, `gcs://`, `gs://` and `r2://` objects. It is
a port of the C++ baseline's httpfs extension, which lives in its own repository (cloned to `../cpp-baseline-httpfs`
at the commit `cpp-baseline/.github/config/extensions/httpfs.cmake` pins). It also holds the HTTP client the other
remote crates share. It sits low in the stack: it depends only on `pintail-common` (the `FileSystem`,
`FileHandle` and `FileOpener` traits, the metadata and download caches) and on external crates for HTTP and TLS.
[`pintail-main`](../pintail-main/README.md) registers its two file systems in every new database, behind the
default cargo feature `httpfs`. [`pintail-azure`](../pintail-azure/README.md) and
[`pintail-aws`](../pintail-aws/README.md) use its HTTP client, and `pintail-aws` its SigV4 date stamps. The design is
§4.2 of [`docs/OBJECT_STORAGE_DESIGN.md`](../../docs/OBJECT_STORAGE_DESIGN.md).

## At a glance

| | |
|---|---|
| Lines of Rust | 6,494 (`find src -name '*.rs' \| xargs cat \| wc -l`), with the unit tests and the test server |
| Entry points | `HttpFileSystem`, `S3FileSystem` (both `impl FileSystem`), `SETTINGS` (the extension's settings), `client::request` / `request_with_body`, `s3::auth::AuthParams::resolve` |
| C++ ported | the httpfs extension: `src/http/httpfs.cpp`, `http_request.cpp`, `http_settings.cpp`, `httpfs_httplib_client.cpp`, the S3 file system, `create_secret_functions.cpp` (in `pintail-main`); `cpp-baseline/src/main/http/http_util.cpp` (retries) and `cpp-baseline/src/common/enums/http_status_code.cpp` |
| Cargo feature | `test-server`: the test HTTP and S3 server, for this crate's tests and for `crates/pintail/tests` |

## Using it

The file systems are built in: no `INSTALL` or `LOAD` is needed to read a URL. `LOAD httpfs` and `INSTALL httpfs`
succeed; `LOAD httpfs`, or the first `SET`/`RESET` of one of its settings, adds the settings, as the C++ baseline
autoloads the extension there.

```sql
SELECT count(*) FROM 'https://example.com/data/t.parquet';
SELECT * FROM read_csv('https://example.com/t.csv');
SET http_retries = 5;
SET extra_http_headers = MAP {'X-Trace': 'abc'};
CREATE SECRET h (TYPE http, EXTRA_HTTP_HEADERS MAP {'Authorization': 'Bearer ...'}, SCOPE 'https://example.com');
```

S3 and S3-compatible stores take their credentials from the best secret of type `s3`, `r2`, `gcs` or `aws` for the
path (longest scope wins), then the `s3_*` settings, then the environment (`AWS_ACCESS_KEY_ID`,
`AWS_SECRET_ACCESS_KEY`, `AWS_SESSION_TOKEN`, `AWS_REGION`, `AWS_DEFAULT_REGION`, `PINTAILDB_S3_ENDPOINT`,
`PINTAILDB_S3_USE_SSL`, `PINTAILDB_S3_KMS_KEY_ID`, `PINTAILDB_S3_REQUESTER_PAYS`). Without keys, requests go
unsigned.

```sql
CREATE SECRET s (TYPE s3, KEY_ID 'AKIA...', SECRET '...', REGION 'eu-west-1');
SELECT sum(amount) FROM 's3://bucket/sales/**/*.parquet';
COPY (SELECT * FROM t) TO 's3://bucket/out/t.parquet';
COPY t TO 's3://bucket/out' (FORMAT parquet, PARTITION_BY (year), OVERWRITE);
ATTACH 's3://bucket/db/sales.db' AS remote;             -- read-only
CREATE SECRET m (TYPE s3, KEY_ID 'k', SECRET 's', ENDPOINT 'localhost:9000', URL_STYLE 'path', USE_SSL false);
CREATE SECRET r (TYPE r2, KEY_ID 'k', SECRET 's', ACCOUNT_ID 'my-account');
```

The secret options of the `config` provider (in `pintail-main`'s `secret/s3_secrets.rs`) are `KEY_ID`, `SECRET`,
`REGION`, `SESSION_TOKEN`, `ENDPOINT`, `URL_STYLE`, `USE_SSL`, `VERIFY_SSL`, `KMS_KEY_ID`, `URL_COMPATIBILITY_MODE`,
`REQUESTER_PAYS` and `EXTRA_HTTP_HEADERS`, plus `ACCOUNT_ID` for `r2` and `BEARER_TOKEN` and `USER_PROJECT` for
`gcs`. The `credential_chain` provider comes from [`pintail-aws`](../pintail-aws/README.md).

Settings (`SETTINGS` in `src/lib.rs`, in the C++ registration order):

| Settings | What they do |
|---|---|
| `http_timeout`, `http_retries`, `http_retry_wait_ms`, `http_retry_backoff`, `http_keep_alive` | the client: timeout per attempt (seconds), retries, wait and backoff, connection reuse |
| `extra_http_headers` | a `MAP(VARCHAR, VARCHAR)` of headers for every request; a secret's map is merged over it |
| `force_download`, `force_download_threshold`, `auto_fallback_to_full_download` | download a file whole with one GET (always, or below a size) |
| `allow_asterisks_in_http_paths` | allow `*` in an HTTP URL |
| `enable_curl_server_cert_verification`, `ca_cert_file` | certificate checks (a secret's `VERIFY_SSL` overrides the first); `ca_cert_file` replaces the built-in roots |
| `enable_server_cert_verification` | registered; the C++ httplib client's setting, which this client does not read |
| `unsafe_disable_etag_checks` | turn off the check that a file did not change since it was opened |
| `httpfs_enable_credential_refresh` | refresh a `credential_chain` secret when S3 answers 401 or 403 |
| `s3_region`, `s3_access_key_id`, `s3_secret_access_key`, `s3_session_token`, `s3_endpoint`, `s3_url_style`, `s3_use_ssl`, `s3_use_global_endpoint`, `s3_kms_key_id`, `s3_url_compatibility_mode`, `s3_requester_pays`, `gcs_user_project` | S3 credentials and addressing, used where no secret matches |
| `s3_uploader_max_filesize`, `s3_uploader_max_parts_per_file` | the part sizes of multipart uploads |

`enable_http_metadata_cache` (a core setting) keeps what a HEAD learned across queries. `disabled_filesystems =
'HTTPFileSystem'` (or `'S3FileSystem'`) turns a file system off.

## Layout

| File | What it holds |
|---|---|
| [`src/lib.rs`](src/lib.rs) | `Setting`, `SETTINGS`; `HttpFileSystem`, its parameters from settings and secrets (`params`, `params_for`), open (HEAD, ranged-GET fallback, the metadata cache, whole downloads), `HttpFile` and its range reads with the ETag check; the unit tests |
| [`src/client.rs`](src/client.rs) | the HTTP client: `HttpParams`, `Method`, `Response`, `RequestError`, `request` / `request_with_body`; hyper over TCP or `tokio-rustls`, the connection pool, redirects, retries |
| [`src/status.rs`](src/status.rs) | `status_message`: the C++ baseline's names of HTTP statuses, for its error texts |
| [`src/s3/mod.rs`](src/s3/mod.rs) | `S3FileSystem`: open, range reads, globs over `ListObjectsV2`, region redirects, writes, `remove_file`, `remove_files` (bulk delete), credential refresh |
| [`src/s3/auth.rs`](src/s3/auth.rs) | `Provider`, `SCHEMES`, `SECRET_TYPES`, `AuthParams` (`S3AuthResolver`: secret, settings, environment), SigV4 signing (`create_headers`), checks of configured headers |
| [`src/s3/endpoint.rs`](src/s3/endpoint.rs) | `Endpoint` (`NormalizedS3Endpoint`): `host`, `host:port`, `http(s)://host/base`, `[ipv6]:port` |
| [`src/s3/url.rs`](src/s3/url.rs) | `ParsedUrl` (`S3Url::Parse`): bucket, key, path or virtual-host addressing; URL encoding |
| [`src/s3/upload.rs`](src/s3/upload.rs) | `Upload` (`S3UploadSession`), `Config`, `Policy`: one PUT or a multipart upload, part sizes, abort |
| [`src/s3/xml.rs`](src/s3/xml.rs) | a small XML reader: S3 `<Error>`, `ListBucketResult`, upload and bulk-delete answers; the request bodies of `CompleteMultipartUpload` and `Delete` |
| [`src/test_server.rs`](src/test_server.rs) | `TestServer` (feature `test-server`): HTTP and a path-style S3 that checks SigV4, over plain TCP or TLS (`TEST_CA_PEM`) |

## Key types and APIs

- `HttpFileSystem` and `S3FileSystem`: implementations of `pintail_common::file_system::FileSystem`. They read the
  statement's settings, secrets and caches through the `FileOpener` passed to each call; `S3FileSystem` also keeps
  the `s3_url_scheme_aliases` prefixes that `apply_settings` gives it, which `can_handle` routes by.
- `client::HttpParams`: timeout, retries, keep-alive, certificate checks, `ca_cert_file`, extra headers, and the
  database's `RemoteStats` counters (`Stats`). `HttpFileSystem::params_for(path, opener, types)` builds it from the
  settings and the best secret of `types`.
- `client::request(method, url, headers, params)` and `request_with_body`: one request with the client's retries,
  returning a `Response` (status, headers, body) or a `RequestError`.
- `s3::auth::AuthParams::resolve(path, opener)`: provider, region, keys or bearer token, endpoint, URL style;
  `create_headers(&params, &Request)` signs a request.
- `s3::upload::Upload`: shared state behind a lock, so several threads can write one file at their own offsets.

## How it works

**The client.** Engine threads are not async. The client keeps its own tokio runtime of two worker threads; a
request is sent there and the calling thread waits for the answer, which also works from inside another runtime
(the server's). It speaks HTTP/1.1 through hyper, over TLS with `tokio-rustls` (the Mozilla roots compiled in, or
those of `ca_cert_file`, or no check when verification is off). Idle connections are kept per origin and per trust
settings. It follows up to 10 redirects and retries failed connections and the statuses the C++ baseline retries
(408, 418, 429, and 5xx except 501, 505 and 511), plus S3's `RequestTimeout`, waiting `http_retry_wait_ms` times
`http_retry_backoff` to the power of the attempt. A POST is not retried.

**HTTP files.** An open sends HEAD for the size, ETag and last-modified time (a ranged GET of the first bytes where
HEAD is refused) unless the opener's metadata cache has them; the cache is the statement's, or the database's with
`enable_http_metadata_cache`, and follows the C++ freshness rules (`Cache-Control`, `Expires`, `Age`). Reads are
range GETs with `If-Match` on a strong ETag; a 412 or a different ETag is the C++ "file changed" error. A server that
answers a range with the whole file has it kept in memory. With `force_download`, or below
`force_download_threshold`, the file is fetched with one GET, shared by the handles of one statement through the
download cache. HTTP files cannot be written.

**S3.** `AuthParams` picks the provider by scheme and resolves credentials and the endpoint: AWS's regional endpoint
unless one is given, `storage.googleapis.com` and path style for GCS, an account endpoint for R2. Requests are signed
with SigV4 (on `ring`), with a GCS bearer token, or not at all. A 301 or 400 that names another region is sent once
more there. A glob lists the bucket from the prefix before the first wildcard, page by page, matches keys a segment
at a time (`**` spans segments) and puts each listed object in the metadata cache, so opening it sends no HEAD.
Writes fill parts: a file that never fills one goes up in one PUT on close; otherwise a multipart upload starts with
the first full part, parts go up from the writing threads at once, closing completes it, and a failure or a dropped,
unclosed file aborts it. Part sizes start at 5 MiB and double over eleven tiers so that `s3_uploader_max_filesize`
fits in `s3_uploader_max_parts_per_file` parts; R2 parts are 8 MiB or more. `remove_files` groups keys by bucket and
credentials and sends `POST ?delete` with up to 1000 keys (700 for R2). When S3 answers 401 or 403 and the secret
has a refresher (a `credential_chain` secret), the secret is rebuilt once and the request retried.

Errors copy the C++ baseline's texts, for example `HTTP HEAD error on '...' (HTTP 404 Not Found)` or `HTTP GET error
reading 's3://...' (HTTP 403 Forbidden)` with S3's code and message.

## Status and gaps

From [`docs/OBJECT_STORAGE_DESIGN.md`](../../docs/OBJECT_STORAGE_DESIGN.md) §6 and the module comments. Not done:

- HTTP proxies (`http_proxy` and its secret options) and HTTP logging.
- Object versions (`s3_version_id_pinning`, GCS generations), SSE-C keys, URL parameters
  (`s3_enable_deprecated_url_parameters`), `s3_url_scheme_aliases`.
- A glob lists flat, one request at a time; not the C++ per-directory strategy or `s3_list_concurrency`.
- A read answered with 200 instead of a range keeps the file for its own handle only, not in the statement's
  downloads; a whole download's copy is not checked against the ETag.
- `ca_cert_file` is read directly, not through the database's file system (`allowed_paths` does not apply), and
  with no `ca_cert_file` the roots are the compiled-in Mozilla set, not the system bundle.
- The client sends its own `User-Agent`. The `config` provider refuses `REFRESH`.
- `RemoveFiles` does not split by credential-refresh identity, as the C++ one does.

## Testing

Unit tests (32) run with:

```
cargo test -p pintail-httpfs --lib -j 2
```

- `src/lib.rs` (14): HEAD and range reads, the HEAD fallback, servers that ignore ranges, retries, closed ports,
  `allow_asterisks_in_http_paths`, the metadata cache and its freshness rules, the ETag checks, whole downloads,
  extra headers, certificate checks with `TEST_CA_PEM`.
- `src/client.rs` (3): retryable statuses, S3's `RequestTimeout`, URL parsing.
- `src/s3/` (15): SigV4 against the C++ test vector, configured headers, unsigned and bearer requests, regional
  endpoints, endpoint normalization, URL styles and encoding, segment matching, XML errors and listings, upload
  part sizes and the upload protocol, bulk-delete bodies, `Content-MD5`.

SQL-level tests are in `crates/pintail`, against `pintail_httpfs::test_server` (no network):

```
cargo test -p pintail --test httpfs -j 2
cargo test -p pintail --test s3 -j 2
```

- [`../pintail/tests/httpfs.rs`](../pintail/tests/httpfs.rs): Parquet, CSV and JSON over HTTP, errors, retries,
  `disabled_filesystems`, autoloading by a setting, certificate checks through settings and secrets, and
  `extra_http_headers` on HTTP and signed on S3.
- [`../pintail/tests/s3.rs`](../pintail/tests/s3.rs): signed reads with secrets and settings, globs over paged
  listings, region correction, uploads (one PUT, multipart, partitioned, OVERWRITE, failures), parts from several
  threads, ATTACH of remote database files, `read_text`/`read_blob`, retries, the metadata cache, changed files,
  block prefetch, and `force_download`.

[`tools/s3_acceptance/run.sh`](../../tools/s3_acceptance/run.sh) runs the same paths against MinIO and the C++
baseline's shell: Parquet and globs from `s3://`, ATTACH of a C++-written database, a multipart COPY read back by
C++, and `pintail-server` serving a remote database. It needs a MinIO binary or a local image; see its header.
