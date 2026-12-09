// Ported from azure-ext/src/azure_extension.cpp (`LoadInternal`: the file systems and the settings) and
// azure-ext/src/azure_filesystem.cpp (`AzureStorageFileSystem`, `AzureFileHandle`, `ParseAzureOptions`), at the
// commit cpp-baseline/.github/config/extensions/azure.cmake pins @ rust-port-baseline
//
//! The C++ baseline's azure extension, built in: [`AzureBlobFileSystem`] (`az://`, `azure://`) and
//! [`AzureDfsFileSystem`] (`abfss://`, `abfs://`), on the Blob Storage and ADLS Gen2 REST APIs, sent through
//! pintail-httpfs's HTTP client and signed here (Shared Key, SAS, or a bearer token of Microsoft Entra ID), in place
//! of the Azure SDK. The `azure` secret type and its providers are in pintail-main (`secret/azure_secrets.rs`); the
//! settings are [`SETTINGS`].
//!
//! Differences from C++: no HTTP proxy (`azure_http_proxy`, a secret's `http_proxy`: refused when given); no read
//! buffer (reads are positional, as every remote file system's here), `azure_read_buffer_size` and
//! `azure_context_caching` are accepted and do nothing; no `azure_http_stats` in EXPLAIN ANALYZE and no HTTP log
//! (`azure_http_logging*`); a bearer token is sent over TLS, or to this machine (C++: TLS only).

#![forbid(unsafe_code)]

pub mod account;
pub mod blob;
pub mod credentials;
pub mod dfs;
pub mod rest;
#[cfg(any(test, feature = "test-server"))]
pub mod test_server;
pub mod url;
pub mod xml;

pub use blob::AzureBlobFileSystem;
pub use dfs::AzureDfsFileSystem;

use account::Account;
use pintail_common::file_system::{FileHandle, FileOpener, glob_match};
use pintail_common::{Error, ErrorKind, Result};
use pintail_httpfs::client::Method;
use rest::RequestFailure;

/// An option `LOAD azure` adds (`AddExtensionOption`).
#[derive(Debug, Clone, Copy)]
pub struct Setting {
    pub name: &'static str,
    /// `VARCHAR`, `BOOLEAN`, `INTEGER`, `BIGINT` or `UBIGINT`
    pub ty: &'static str,
    /// the default, as text; `None` for NULL
    pub default: Option<&'static str>,
    pub description: &'static str,
}

/// `AzureOptions::WRITE_BLOCK_SIZE_DEFAULT`: 8 MiB.
pub const WRITE_BLOCK_SIZE_DEFAULT: u64 = 8 * 1024 * 1024;
/// `AzureOptions::WRITE_BLOCK_SIZE_MAX`: 4000 MiB, Azure's largest block.
pub const WRITE_BLOCK_SIZE_MAX: u64 = 4000 * 1024 * 1024;

/// The settings of the azure extension, in the order `LoadInternal` adds them.
pub const SETTINGS: &[Setting] = &[
    Setting {
        name: "azure_storage_connection_string",
        ty: "VARCHAR",
        default: None,
        description: "Azure connection string, used for authenticating and configuring azure requests",
    },
    Setting {
        name: "azure_account_name",
        ty: "VARCHAR",
        default: None,
        description: "Azure account name, when set, the extension will attempt to automatically detect credentials",
    },
    Setting {
        name: "azure_credential_chain",
        ty: "VARCHAR",
        default: None,
        description: "Ordered list of Azure credential providers, in string format separated by ';'. E.g. \
                      'cli;workload_identity;managed_identity;env'",
    },
    Setting {
        name: "azure_endpoint",
        ty: "VARCHAR",
        default: Some("blob.core.windows.net"),
        description: "Override the azure endpoint for when the Azure credential providers are used.",
    },
    Setting {
        name: "azure_http_stats",
        ty: "BOOLEAN",
        default: Some("false"),
        description: "Include http info from the Azure Storage in the explain analyze statement.",
    },
    Setting {
        name: "azure_http_logging",
        ty: "BOOLEAN",
        default: Some("true"),
        description: "Enable Azure HTTP request logging into the PintailDB HTTP log. When true (default), logging \
                      follows PintailDB's HTTP log settings (see enable_logging('HTTP')). Set to false to disable \
                      Azure HTTP logging.",
    },
    Setting {
        name: "azure_http_logging_redact_query_params",
        ty: "VARCHAR",
        default: Some("sig"),
        description: "Semicolon-separated list of URL query parameter names to redact in HTTP logs. Defaults to \
                      'sig'.",
    },
    Setting {
        name: "azure_http_logging_redact_headers",
        ty: "VARCHAR",
        default: Some("Authorization"),
        description: "Semicolon-separated list of header names to redact in HTTP logs (both request and response). \
                      Defaults to 'Authorization'.",
    },
    Setting {
        name: "azure_context_caching",
        ty: "BOOLEAN",
        default: Some("true"),
        description: "Enable/disable the caching of some context when performing queries. This cache is by default \
                      enable, and will for a given connection keep a local context when performing a query. If you \
                      suspect that the caching is causing some side effect you can try to disable it by setting this \
                      option to false.",
    },
    Setting {
        name: "azure_transport_option_type",
        ty: "VARCHAR",
        default: Some("default"),
        description: "Underlying adapter to use with the Azure SDK. Read more about the adapter at \
                      https://github.com/Azure/azure-sdk-for-cpp/blob/main/doc/HttpTransportAdapter.md. Valid values \
                      are: default, curl",
    },
    Setting {
        name: "azure_read_transfer_concurrency",
        ty: "INTEGER",
        default: Some("5"),
        description: "Maximum number of threads the Azure client can use for a single parallel read. If \
                      azure_read_transfer_chunk_size is less than azure_read_buffer_size then setting this > 1 will \
                      allow the Azure client to do concurrent requests to fill the buffer.",
    },
    Setting {
        name: "azure_read_transfer_chunk_size",
        ty: "BIGINT",
        default: Some("8388608"),
        description: "Maximum size in bytes that the Azure client will read in a single request. It is recommended \
                      that this is a factor of azure_read_buffer_size.",
    },
    Setting {
        name: "azure_read_buffer_size",
        ty: "UBIGINT",
        default: Some("8388608"),
        description: "Size of the read buffer. It is recommended that this is evenly divisible by \
                      azure_read_transfer_chunk_size.",
    },
    Setting {
        name: "azure_write_block_size",
        ty: "UBIGINT",
        default: Some("8388608"),
        description: "Size in bytes of each block for Blob/DFS writes. 0 restores the default (8 MiB). Max 4000 MiB \
                      (Azure per-request limit). Azure hard-limits a blob to 50,000 blocks; increase this to write \
                      files larger than 50,000 × azure_write_block_size bytes.",
    },
    Setting {
        name: "azure_write_staged_blocks_per_commit",
        ty: "UBIGINT",
        default: Some("0"),
        description: "Number of blocks staged before an intermediate CommitBlockList. 0 (default) disables \
                      intermediate commits; the full block list is committed on close. Non-zero values make partial \
                      writes visible sooner at the cost of extra commit RPCs. Does not affect the 50,000-block blob \
                      limit; increase azure_write_block_size for that.",
    },
    Setting {
        name: "azure_http_proxy",
        ty: "VARCHAR",
        default: None,
        description: "Proxy to use when login & performing request to azure. By default it will use the HTTP_PROXY \
                      environment variable if set.",
    },
    Setting {
        name: "azure_proxy_user_name",
        ty: "VARCHAR",
        default: None,
        description: "Http proxy user name if needed.",
    },
    Setting {
        name: "azure_proxy_password",
        ty: "VARCHAR",
        default: None,
        description: "Http proxy password if needed.",
    },
];

/// Where a setting starts: its default, but `azure_http_proxy` starts from `HTTP_PROXY`, as in C++.
pub fn setting_default(setting: &Setting) -> Option<String> {
    if setting.name == "azure_http_proxy" {
        return std::env::var("HTTP_PROXY").ok();
    }
    setting.default.map(str::to_string)
}

/// `AzureOptions`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Options {
    pub read_transfer_concurrency: usize,
    pub read_transfer_chunk_size: u64,
    pub write_block_size: u64,
    pub write_staged_blocks_per_commit: u64,
}

impl Options {
    /// `AzureStorageFileSystem::ParseAzureOptions`.
    pub fn from_opener(opener: &dyn FileOpener) -> Result<Self> {
        let number = |name: &str| {
            let text = account::setting(opener, name);
            if text.is_empty() {
                None
            } else {
                text.parse::<i64>().ok()
            }
        };
        let write_block_size = match number("azure_write_block_size") {
            Some(size) if size as u64 > WRITE_BLOCK_SIZE_MAX => {
                return Err(Error::new(
                    ErrorKind::InvalidInput,
                    "azure_write_block_size must be at most 4000 MiB",
                ));
            }
            Some(size) if size > 0 => size as u64,
            _ => WRITE_BLOCK_SIZE_DEFAULT,
        };
        Ok(Self {
            read_transfer_concurrency: number("azure_read_transfer_concurrency").map_or(5, |n| n.max(1) as usize),
            read_transfer_chunk_size: number("azure_read_transfer_chunk_size")
                .map_or(8 * 1024 * 1024, |n| n.max(1) as u64),
            write_block_size,
            write_staged_blocks_per_commit: number("azure_write_staged_blocks_per_commit")
                .map_or(0, |n| n.max(0) as u64),
        })
    }
}

/// What a file's properties say of it (`AzureFileHandle`'s file info).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Properties {
    pub size: u64,
    /// microseconds since 1970
    pub last_modified: Option<i64>,
    /// without quotes (`StripETagQuotes`)
    pub etag: String,
    pub is_directory: bool,
}

/// `AzureStorageFileSystem::StripETagQuotes`.
pub fn strip_etag_quotes(etag: &str) -> String {
    if etag.len() >= 2 && etag.starts_with('"') && etag.ends_with('"') {
        etag[1..etag.len() - 1].to_string()
    } else {
        etag.to_string()
    }
}

/// An HTTP date in microseconds since 1970.
pub fn http_date_micros(text: &str) -> Option<i64> {
    let time = httpdate::parse_http_date(text.trim()).ok()?;
    i64::try_from(time.duration_since(std::time::UNIX_EPOCH).ok()?.as_micros()).ok()
}

fn io_error(message: String) -> Error {
    Error::new(ErrorKind::Io, message)
}

/// `AzureStorageFileSystem::LoadFileInfo`'s errors: Azure's answer, or anything else.
fn open_error(path: &str, failure: RequestFailure) -> Error {
    match failure {
        RequestFailure::Storage(error) => io_error(format!(
            "AzureStorageFileSystem open file '{path}' failed with code '{}', Reason Phrase: '{}', Message: '{}'",
            error.code, error.reason, error.message
        )),
        RequestFailure::Other(message) => io_error(format!(
            "AzureStorageFileSystem could not open file: '{path}', unknown error occurred, this could mean the \
             credentials used were wrong. Original error message: '{message}' "
        )),
    }
}

/// `<file system> <operation> of/to <path> failed with <code> Reason Phrase: <reason>`, the errors of the other
/// operations.
fn operation_error(file_system: &str, operation: &str, path: &str, failure: RequestFailure) -> Error {
    match failure {
        RequestFailure::Storage(error) => io_error(format!(
            "{file_system} {operation} {path} failed with {} Reason Phrase: {}",
            error.code, error.reason
        )),
        RequestFailure::Other(message) => io_error(message),
    }
}

/// `Match` of azure_blob_filesystem.cpp (s3fs.cpp's): whether `key`'s segments match `pattern`'s, `**` matching any
/// number of them.
pub fn segments_match(key: &[&str], pattern: &[&str]) -> bool {
    match (key.split_first(), pattern.split_first()) {
        (_, Some((&"**", rest))) => rest.is_empty() || (0..key.len()).any(|skip| segments_match(&key[skip..], rest)),
        (Some((first, key_rest)), Some((pattern_first, pattern_rest))) => {
            glob_match(first.as_bytes(), pattern_first.as_bytes()) && segments_match(key_rest, pattern_rest)
        }
        (None, None) => true,
        _ => false,
    }
}

/// The properties a listing gave of a file, in the opener's metadata cache, so that opening it asks nothing (C++
/// hands them to the handle, `ExtendedOpenFileInfo`).
fn remember_listed(opener: &dyn FileOpener, path: &str, properties: &Properties) {
    if let (Some(cache), Some(last_modified)) = (opener.metadata_cache(), properties.last_modified)
        && !properties.etag.is_empty()
        && !properties.is_directory
    {
        cache.insert(
            path,
            pintail_common::file_system::CachedMetadata {
                size: properties.size,
                last_modified: Some(last_modified),
                etag: properties.etag.clone(),
                valid_until: None,
                object_version: None,
            },
        );
    }
}

/// What the opener's metadata cache has of `path`.
fn cached_properties(opener: &dyn FileOpener, path: &str) -> Option<Properties> {
    let entry = opener
        .metadata_cache()?
        .find(path, pintail_common::file_system::metadata_cache::now_micros())?;
    Some(Properties {
        size: entry.size,
        last_modified: entry.last_modified,
        etag: entry.etag,
        is_directory: false,
    })
}

/// A file opened for reading: its properties, read with range requests of at most `azure_read_transfer_chunk_size`,
/// up to `azure_read_transfer_concurrency` at once (`DownloadTo`).
struct ReadFile {
    path: String,
    /// the file's URL, for the requests
    url: String,
    account: Account,
    properties: Properties,
    options: Options,
    /// the file system's name, for its errors
    file_system: &'static str,
}

impl ReadFile {
    fn read_range(&self, buf: &mut [u8], offset: u64) -> std::result::Result<(), RequestFailure> {
        let end = offset + buf.len() as u64 - 1;
        let response = rest::send(
            Method::Get,
            &self.url,
            &[("x-ms-range", format!("bytes={offset}-{end}"))],
            bytes::Bytes::new(),
            &self.account.credential,
            &self.account.params,
        )?;
        let count = buf.len().min(response.body.len());
        buf[..count].copy_from_slice(&response.body[..count]);
        if count < buf.len() {
            return Err(RequestFailure::Other(format!(
                "the server sent {count} bytes of the {} asked for",
                buf.len()
            )));
        }
        Ok(())
    }
}

impl FileHandle for ReadFile {
    fn path(&self) -> &str {
        &self.path
    }

    /// `ReadRange`.
    fn read_at(&self, buf: &mut [u8], offset: u64) -> Result<usize> {
        if offset >= self.properties.size || buf.is_empty() {
            return Ok(0);
        }
        let len = buf
            .len()
            .min(usize::try_from(self.properties.size - offset).unwrap_or(usize::MAX));
        let chunk = usize::try_from(self.options.read_transfer_chunk_size).unwrap_or(usize::MAX);
        let chunks: Vec<(usize, &mut [u8])> = buf[..len]
            .chunks_mut(chunk)
            .enumerate()
            .map(|(i, part)| (i * chunk, part))
            .collect();
        let result = if chunks.len() == 1 || self.options.read_transfer_concurrency <= 1 {
            chunks
                .into_iter()
                .try_for_each(|(at, part)| self.read_range(part, offset + at as u64))
        } else {
            // up to `azure_read_transfer_concurrency` requests at once, each thread its share of the chunks
            let threads = self.options.read_transfer_concurrency.min(chunks.len());
            let mut shares: Vec<Vec<(usize, &mut [u8])>> = (0..threads).map(|_| Vec::new()).collect();
            for (i, chunk) in chunks.into_iter().enumerate() {
                shares[i % threads].push(chunk);
            }
            std::thread::scope(|scope| {
                let handles: Vec<_> = shares
                    .into_iter()
                    .map(|share| {
                        scope.spawn(move || {
                            share
                                .into_iter()
                                .try_for_each(|(at, part)| self.read_range(part, offset + at as u64))
                        })
                    })
                    .collect();
                handles
                    .into_iter()
                    .map(|handle| {
                        handle
                            .join()
                            .unwrap_or_else(|_| Err(RequestFailure::Other("a read failed".into())))
                    })
                    .collect::<std::result::Result<Vec<()>, _>>()
                    .map(|_| ())
            })
        };
        result.map_err(|failure| operation_error(self.file_system, "Read to", &format!("'{}'", self.path), failure))?;
        Ok(len)
    }

    fn write_at(&self, _buf: &[u8], _offset: u64) -> Result<()> {
        Err(Error::new(
            ErrorKind::Internal,
            "Write called on file opened in read mode",
        ))
    }

    fn size(&self) -> Result<u64> {
        Ok(self.properties.size)
    }

    fn last_modified(&self) -> Result<Option<i64>> {
        Ok(self.properties.last_modified)
    }

    fn version_tag(&self) -> Result<String> {
        Ok(self.properties.etag.clone())
    }

    fn sync(&self) -> Result<()> {
        Ok(())
    }

    fn truncate(&self, _len: u64) -> Result<()> {
        Err(Error::new(
            ErrorKind::NotImplemented,
            format!("{}: Truncate is not implemented!", self.file_system),
        ))
    }

    fn on_disk(&self) -> bool {
        false
    }
}

/// The checks of `CreateHandle` on the flags of an open.
fn check_flags(flags: pintail_common::file_system::OpenFlags, what: &str) -> Result<()> {
    if flags.append {
        return Err(Error::new(
            ErrorKind::NotImplemented,
            format!("Unsupported: cannot open an Azure {what} in append mode"),
        ));
    }
    if flags.read && (flags.write || flags.append) {
        return Err(Error::new(
            ErrorKind::NotImplemented,
            format!("Unsupported: cannot open an Azure {what} in read+write mode"),
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn segments() {
        let key: Vec<&str> = "a/b/c.csv".split('/').collect();
        assert!(segments_match(&key, &["a", "**"]));
        assert!(segments_match(&key, &["**", "*.csv"]));
        assert!(segments_match(&key, &["a", "*", "c.csv"]));
        assert!(!segments_match(&key, &["a", "*.csv"]));
    }

    #[test]
    fn etags_and_dates() {
        assert_eq!(strip_etag_quotes("\"0x8D\""), "0x8D");
        assert_eq!(strip_etag_quotes("0x8D"), "0x8D");
        assert_eq!(http_date_micros("Thu, 01 Jan 1970 00:00:01 GMT"), Some(1_000_000));
    }
}
