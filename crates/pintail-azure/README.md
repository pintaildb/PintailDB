# pintail-azure

`pintail-azure` holds the Azure file systems of PintailDB: `AzureBlobFileSystem` for Blob Storage (`az://`,
`azure://`) and `AzureDfsFileSystem` for ADLS Gen2 (`abfss://`, `abfs://`). It talks to the Blob and DFS REST APIs
directly, signing requests with Shared Key, a SAS token or a Microsoft Entra ID bearer token, so SQL users can read,
glob and `COPY ... TO` Azure paths with an `azure` secret or the `azure_*` settings. Requests go through the HTTP
client of `pintail-httpfs`; `pintail-main` registers both file systems and the `azure` secret type in every new
database.

## Files

| File | What it does |
|---|---|
| `src/lib.rs` | `SETTINGS` and `setting_default` (the `azure_*` settings), `Options::from_opener`, and the read handle both file systems share (chunked, concurrent range GETs) |
| `src/url.rs` | `parse_url`, `ParsedUrl`, `BLOB_PREFIXES`, `DFS_PREFIXES`: splits short and fully qualified Azure paths into account, container and path |
| `src/account.rs` | `Account`, `connect_blob`, `connect_dfs`, `lookup_secret`: picks the service URL and credential for a path from the best `azure` secret or the settings; `default_secret_scope` |
| `src/credentials.rs` | `Credential` (Shared Key, SAS, bearer, anonymous), the `TokenSource` trait and its sources (`ClientSecret`, `ClientCertificate`, `WorkloadIdentity`, `ManagedIdentity`, `Environment`, Azure CLI, chains), `CachedToken` |
| `src/rest.rs` | `send`: signs and sends one request (`API_VERSION`, `string_to_sign`, `shared_key_authorization`) and turns failures into `StorageError` / `RequestFailure` |
| `src/blob.rs` | `AzureBlobFileSystem`: properties, `List Blobs` globs, block-blob writes (`Put Block`, `Put Block List`), deletes and existence checks |
| `src/dfs.rs` | `AzureDfsFileSystem`: properties, `List Paths` directory walks (`parse_paths`), writes by append and flush, deletes |
| `src/xml.rs` | `parse_listing`, `parse_error`, `block_list`: Blob Storage listing and error XML, and the block list body |
| `src/test_server.rs` | `TestServer` (feature `test-server`): a mock storage account with Blob and DFS calls, an Entra ID token endpoint and a managed identity endpoint, checking every signature |
