# pintail-httpfs

`pintail-httpfs` holds the remote file systems of PintailDB and the HTTP client they share. `HttpFileSystem` reads
`http://` and `https://` files, and `S3FileSystem` reads and writes `s3://`, `s3a://`, `s3n://`, `gcs://`, `gs://`
and `r2://` objects (and those of the schemes `s3_url_scheme_aliases` names, as plain S3), so any reader takes a URL (`SELECT * FROM 'https://.../t.parquet'`, `read_csv('s3://...')`,
globs over buckets), `COPY ... TO 's3://...'` uploads, and `ATTACH 's3://...'` opens a database file read-only. It
also defines the `http_*`, `s3_*` and related settings and resolves credentials from `s3`, `r2`, `gcs` and `aws`
secrets. `pintail-main` registers both file systems in every new database, and `pintail-azure` and `pintail-aws`
send their requests through its client.

## Files

| File | What it does |
|---|---|
| `src/lib.rs` | `SETTINGS` (the settings this crate adds) and `HttpFileSystem`: opens a URL with HEAD (or a ranged GET), uses the metadata and download caches, reads with range GETs and an ETag check (`HttpFile`); `params` / `params_for` build `HttpParams` from settings and secrets |
| `src/client.rs` | the HTTP client: `HttpParams`, `Method`, `Response`, `RequestError`, `request` / `request_with_body` over hyper and `tokio-rustls`, with connection reuse, redirects, retries and `http_proxy` |
| `src/log.rs` | `Attempt`, `message`, `log_url`: the `HTTP` log entry of each request attempt, with headers and query strings redacted |
| `src/status.rs` | `status_message`: the name of each HTTP status code, for error messages |
| `src/s3/glob.rs` | `S3GlobResult`: a glob's listings, flat or by directory several at once, and C++'s `Match` |
| `src/s3/mod.rs` | `S3FileSystem`: signed opens and range reads, globs over `ListObjectsV2`, region redirects, uploads, `remove_file` and bulk `remove_files`, credential refresh on 401/403 |
| `src/s3/auth.rs` | `Provider`, `SCHEMES`, `SECRET_TYPES`, `AuthParams::resolve`: credentials and endpoint from secret, settings or environment; `create_headers` signs with SigV4 or a GCS bearer token |
| `src/s3/endpoint.rs` | `Endpoint::parse`: normalizes `s3_endpoint` / `ENDPOINT` values: a host name (optionally with `:9000`-style suffix), a URL with a base path, or a bracketed IPv6 address |
| `src/s3/url.rs` | `ParsedUrl`: bucket, key and request URL in path or virtual-host style; `encode` / `decode` and URL query parameters |
| `src/s3/upload.rs` | `Upload`, `Config`, `Policy`: writes an object as one PUT or a multipart upload, chooses part sizes, aborts on failure |
| `src/s3/version.rs` | object versions: pins S3 `versionId` with `s3_version_id_pinning` and checks GCS generations on every read |
| `src/s3/xml.rs` | `parse_error`, `parse_listing`, `parse_upload_response`, `parse_delete_objects`; builds the `CompleteMultipartUpload` and `Delete` bodies |
| `src/test_server.rs` | `TestServer` and `TestProxy` (feature `test-server`): an in-memory HTTP and path-style S3 server that checks SigV4, over TCP or TLS (`TEST_CA_PEM`), and an HTTP proxy |
