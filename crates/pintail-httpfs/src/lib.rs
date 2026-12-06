// Ported from cpp-baseline-httpfs/src/http/httpfs.cpp and cpp-baseline-httpfs/src/http/http_request.cpp (`HTTPFileSystem`,
// `HTTPFileHandle`), and cpp-baseline-httpfs/src/http/http_settings.cpp, at the commit ../cpp-baseline pins
// (.github/config/extensions/httpfs.cmake) @ rust-port-baseline
//
//! The remote file systems of PintailDB (docs/OBJECT_STORAGE_DESIGN.md §4.2), a port of the C++ baseline's `httpfs` extension:
//! [`HttpFileSystem`] here, and [`s3::S3FileSystem`] (`s3://`, `gs://`, `r2://`, ...) in `s3`; S3 files can also be
//! written (uploads), HTTP files only read.
//!
//! [`HttpFileSystem`] reads `http://` and `https://` files. A file is opened with a HEAD request
//! for its size, ETag and last-modified time (a ranged GET of its first bytes where HEAD is refused), and read with
//! range requests; a server that answers a range with the whole file has it kept, and served from memory after.
//!
//! Differences from C++, for now: no metadata cache across opens (`enable_http_metadata_cache`), no full download up
//! front (`force_download`), no ETag check between reads (`unsafe_disable_etag_checks`), no `extra_http_headers`,
//! `http_proxy` or HTTP logging; the client is this crate's own (`client.rs`), not curl or httplib.

pub mod client;
pub mod s3;
mod status;
#[cfg(any(test, feature = "test-server"))]
pub mod test_server;

use bytes::Bytes;
use client::{HttpParams, Method, RequestError, Response};
use parking_lot::Mutex;
use pintail_common::file_system::{FileHandle, FileOpener, FileStats, FileSystem, OpenFlags};
use pintail_common::{Error, ErrorKind, Result};
pub use s3::S3FileSystem;
pub use status::status_message;

/// A setting of the extension: its name, type, default (`None` for NULL) and description.
#[derive(Debug, Clone, Copy)]
pub struct Setting {
    pub name: &'static str,
    pub ty: &'static str,
    pub default: Option<&'static str>,
    pub description: &'static str,
}

const fn setting(
    name: &'static str,
    ty: &'static str,
    default: Option<&'static str>,
    description: &'static str,
) -> Setting {
    Setting {
        name,
        ty,
        default,
        description,
    }
}

/// `HTTPSettings::Register` and `S3Settings::Register`: the settings of the extension, in the order C++ registers
/// them. Those this crate reads are marked in [`HttpFileSystem::params`] and `s3::auth`; the S3 settings it has no
/// use for yet (the uploader's, `s3_list_concurrency`, ...) come with the steps that use them.
pub const SETTINGS: &[Setting] = &[
    setting(
        "http_timeout",
        "UBIGINT",
        Some("30"),
        "HTTP timeout read/write/connection/retry (in seconds)",
    ),
    setting("http_retries", "UBIGINT", Some("3"), "HTTP retries on I/O error"),
    setting("http_retry_wait_ms", "UBIGINT", Some("100"), "Time between retries"),
    setting(
        "http_retry_backoff",
        "FLOAT",
        Some("4.0"),
        "Backoff factor for exponentially increasing retry wait time",
    ),
    setting(
        "http_keep_alive",
        "BOOLEAN",
        Some("true"),
        "Keep alive connections. Setting this to false can help when running into connection failures",
    ),
    setting(
        "force_download",
        "BOOLEAN",
        Some("false"),
        "Forces upfront download of file",
    ),
    setting(
        "auto_fallback_to_full_download",
        "BOOLEAN",
        Some("true"),
        "Allows automatically falling back to full file downloads when possible.",
    ),
    setting(
        "allow_asterisks_in_http_paths",
        "BOOLEAN",
        Some("false"),
        "Allow '*' character in URLs users can query",
    ),
    setting(
        "enable_server_cert_verification",
        "BOOLEAN",
        Some("false"),
        "Enable server side certificate verification.",
    ),
    setting(
        "ca_cert_file",
        "VARCHAR",
        Some(""),
        "Path to a custom certificate file for self-signed certificates.",
    ),
    setting("s3_region", "VARCHAR", None, "S3 Region"),
    setting("s3_access_key_id", "VARCHAR", None, "S3 Access Key ID"),
    setting("s3_secret_access_key", "VARCHAR", None, "S3 Access Key"),
    setting("s3_session_token", "VARCHAR", None, "S3 Session Token"),
    setting("s3_endpoint", "VARCHAR", None, "S3 Endpoint"),
    setting("s3_url_style", "VARCHAR", Some("vhost"), "S3 URL style"),
    setting("s3_use_ssl", "BOOLEAN", Some("true"), "S3 use SSL"),
    setting(
        "s3_use_global_endpoint",
        "BOOLEAN",
        Some("false"),
        "Address S3 buckets of unknown region through s3.amazonaws.com, which routes to their region and reports a \
         wrong region in a way a browser can read",
    ),
    setting("s3_kms_key_id", "VARCHAR", None, "S3 KMS Key ID"),
    setting(
        "s3_url_compatibility_mode",
        "BOOLEAN",
        Some("false"),
        "Disable Globs and Query Parameters on S3 URLs",
    ),
    setting(
        "s3_requester_pays",
        "BOOLEAN",
        Some("false"),
        "S3 use requester pays mode",
    ),
    setting(
        "gcs_user_project",
        "VARCHAR",
        None,
        "GCS billing project for Requester Pays",
    ),
    setting(
        "s3_uploader_max_filesize",
        "VARCHAR",
        Some("80GB"),
        "Maximum size of an S3 upload",
    ),
    setting(
        "s3_uploader_max_parts_per_file",
        "UBIGINT",
        Some("10000"),
        "Maximum number of parts in an S3 multipart upload",
    ),
];

/// `HTTPFileSystem`.
#[derive(Debug, Default)]
pub struct HttpFileSystem;

impl HttpFileSystem {
    /// `HTTPFSParams::ReadFrom`: the request parameters from the client's settings, their defaults where it has none.
    pub fn params(opener: &dyn FileOpener) -> HttpParams {
        let text = |name: &str| opener.setting(name).and_then(|value| value.try_to_string().ok());
        let mut params = HttpParams::default();
        if let Some(timeout) = text("http_timeout").and_then(|t| t.parse().ok()) {
            params.timeout = timeout;
        }
        if let Some(retries) = text("http_retries").and_then(|t| t.parse().ok()) {
            params.retries = retries;
        }
        if let Some(wait) = text("http_retry_wait_ms").and_then(|t| t.parse().ok()) {
            params.retry_wait_ms = wait;
        }
        if let Some(backoff) = text("http_retry_backoff").and_then(|t| t.parse().ok()) {
            params.retry_backoff = backoff;
        }
        if let Some(keep_alive) = text("http_keep_alive") {
            params.keep_alive = keep_alive != "false";
        }
        if let Some(file) = text("ca_cert_file") {
            params.ca_cert_file = file;
        }
        params.stats = client::Stats(opener.remote_stats());
        params
    }
}

/// The error of a request that got no response (`HTTPUtil::Request`, its last lines).
fn request_error(error: RequestError, method: Method, url: &str) -> Error {
    Error::new(
        ErrorKind::Io,
        format!("{} error for HTTP {} to '{url}'", error.0, method.name()),
    )
}

/// `HTTPFileSystem::GetHTTPError`: a response whose status is not what the request needed.
fn status_error(response: &Response, method: Method, url: &str) -> Error {
    let details = if response.status == 416 {
        " This could mean the file was changed. Try disabling the pintaildb http metadata cache if enabled, and confirm \
         the server supports range requests."
    } else {
        ""
    };
    Error::new(
        ErrorKind::Http,
        format!(
            "HTTP {} error on '{url}' (HTTP {} {}){details}",
            method.name(),
            response.status,
            status_message(response.status)
        ),
    )
}

/// `HTTPFileInfoParser::TryParseContentRange`: the size of the whole file in `bytes a-b/size`.
fn content_range_size(response: &Response) -> Option<u64> {
    let range = response.header("content-range")?;
    range.rsplit_once('/')?.1.trim().parse().ok()
}

/// `HTTPFileInfoParser::TryParseContentLength`.
fn content_length(response: &Response) -> Option<u64> {
    response.header("content-length")?.trim().parse().ok()
}

/// What an open learns of a file (`HTTPMetadataCacheEntry`).
#[derive(Debug, Clone)]
struct FileInfo {
    size: u64,
    etag: String,
    last_modified: Option<i64>,
    /// the whole file, where the server sent it all
    body: Option<Bytes>,
}

impl FileInfo {
    /// `HTTPFileHandle::ReadFileInfo`.
    fn from_response(response: &Response, whole: bool) -> Self {
        let size = content_range_size(response)
            .or_else(|| content_length(response))
            .unwrap_or(0);
        let last_modified = response
            .header("last-modified")
            .and_then(|text| httpdate::parse_http_date(text).ok())
            .and_then(|time| time.duration_since(std::time::UNIX_EPOCH).ok())
            .and_then(|since| i64::try_from(since.as_micros()).ok());
        Self {
            size,
            etag: response.header("etag").unwrap_or_default().to_string(),
            last_modified,
            body: whole.then(|| response.body.clone()),
        }
    }
}

/// `HTTPFileHandle::RequestFileInfo` and `RetryFileInfoWithRange`: what the server says of `url`, or `None` where it
/// says there is no such file.
fn file_info(url: &str, params: &HttpParams) -> Result<Option<FileInfo>> {
    let head = client::request(Method::Head, url, &[], params).map_err(|e| request_error(e, Method::Head, url))?;
    if head.status == 200 {
        return Ok(Some(FileInfo::from_response(&head, false)));
    }
    if head.status == 404 {
        return Ok(None);
    }
    if head.status == 301 {
        return Err(status_error(&head, Method::Head, url));
    }
    // a server that refuses HEAD: the first two bytes, whose Content-Range has the size
    let range = [("Range".to_string(), "bytes=0-1".to_string())];
    let get = client::request(Method::Get, url, &range, params).map_err(|e| request_error(e, Method::Get, url))?;
    match get.status {
        206 | 202 => Ok(Some(FileInfo::from_response(&get, false))),
        200 => Ok(Some(FileInfo::from_response(&get, true))),
        404 => Ok(None),
        _ => Err(status_error(&get, Method::Get, url)),
    }
}

/// `HTTPFileHandle`: an open `http(s)://` file.
#[derive(Debug)]
struct HttpFile {
    url: String,
    info: FileInfo,
    params: HttpParams,
    /// the whole file, once a server sent it all (`CachedFileHandle` of a full download)
    whole: Mutex<Option<Bytes>>,
}

impl HttpFile {
    fn copy(data: &[u8], buf: &mut [u8], offset: u64) -> usize {
        let start = usize::try_from(offset).unwrap_or(usize::MAX).min(data.len());
        let count = buf.len().min(data.len() - start);
        buf[..count].copy_from_slice(&data[start..start + count]);
        count
    }
}

impl FileHandle for HttpFile {
    fn path(&self) -> &str {
        &self.url
    }

    /// `HTTPFileSystem::ReadAt`: a range request, or the whole file where the server sent it all.
    fn read_at(&self, buf: &mut [u8], offset: u64) -> Result<usize> {
        if offset >= self.info.size || buf.is_empty() {
            return Ok(0);
        }
        let len = buf
            .len()
            .min(usize::try_from(self.info.size - offset).unwrap_or(usize::MAX));
        if let Some(whole) = &*self.whole.lock() {
            return Ok(Self::copy(whole, &mut buf[..len], offset));
        }
        let end = offset.checked_add(len as u64 - 1).ok_or_else(|| {
            Error::new(
                ErrorKind::Io,
                format!("HTTP read range overflow for file \"{}\"", self.url),
            )
        })?;
        let range = [("Range".to_string(), format!("bytes={offset}-{end}"))];
        let response = client::request(Method::Get, &self.url, &range, &self.params)
            .map_err(|e| request_error(e, Method::Get, &self.url))?;
        match response.status {
            206 | 202 => Ok(Self::copy(&response.body, &mut buf[..len], 0)),
            // the server ignored the range: what it sent is the whole file (`FullDownload`)
            200 => {
                let read = Self::copy(&response.body, &mut buf[..len], offset);
                *self.whole.lock() = Some(response.body);
                Ok(read)
            }
            _ => Err(status_error(&response, Method::Get, &self.url)),
        }
    }

    fn write_at(&self, _buf: &[u8], _offset: u64) -> Result<()> {
        Err(Error::new(
            ErrorKind::NotImplemented,
            "Writing to HTTP files not implemented",
        ))
    }

    fn size(&self) -> Result<u64> {
        Ok(self.info.size)
    }

    fn last_modified(&self) -> Result<Option<i64>> {
        Ok(self.info.last_modified)
    }

    fn version_tag(&self) -> Result<String> {
        Ok(self.info.etag.clone())
    }

    fn sync(&self) -> Result<()> {
        Err(Error::new(
            ErrorKind::NotImplemented,
            "FileSync for HTTP files not implemented",
        ))
    }

    fn truncate(&self, _len: u64) -> Result<()> {
        Err(Error::new(
            ErrorKind::NotImplemented,
            "HTTPFileSystem: Truncate is not implemented!",
        ))
    }

    fn on_disk(&self) -> bool {
        false
    }
}

impl FileSystem for HttpFileSystem {
    fn name(&self) -> &str {
        "HTTPFileSystem"
    }

    /// `HTTPFileSystem::CanHandleFile`.
    fn can_handle(&self, path: &str) -> bool {
        path.starts_with("https://") || path.starts_with("http://")
    }

    fn open(&self, path: &str, flags: OpenFlags, opener: &dyn FileOpener) -> Result<Box<dyn FileHandle>> {
        if flags.write || flags.append || flags.create || flags.create_new {
            return Err(Error::new(
                ErrorKind::NotImplemented,
                "Writing to HTTP files not implemented",
            ));
        }
        let params = Self::params(opener);
        let Some(mut info) = file_info(path, &params)? else {
            // `RequestFileInfo`: a file that is not there is the HEAD's 404
            return Err(Error::new(
                ErrorKind::Http,
                format!("HTTP HEAD error on '{path}' (HTTP 404 {})", status_message(404)),
            ));
        };
        let whole = info.body.take();
        Ok(Box::new(HttpFile {
            url: path.to_string(),
            info,
            params,
            whole: Mutex::new(whole),
        }))
    }

    /// `HTTPFileSystem::Glob`: a URL is no pattern; with `*` in it, an error unless `allow_asterisks_in_http_paths`.
    fn glob(&self, pattern: &str, opener: &dyn FileOpener) -> Result<Vec<String>> {
        let allowed = opener
            .setting("allow_asterisks_in_http_paths")
            .and_then(|value| value.try_to_string().ok())
            .is_some_and(|value| value == "true");
        if pattern.contains('*') && !allowed {
            return Err(Error::new(
                ErrorKind::InvalidInput,
                "Globs (`*`) for generic HTTP file is are not supported.\nConsider `SET allow_asterisks_in_http_paths \
                 = true;` to allow this behaviour",
            ));
        }
        Ok(vec![pattern.to_string()])
    }

    /// `HTTPFileSystem::FileExists`: whether it opens.
    fn file_exists(&self, path: &str, opener: &dyn FileOpener) -> Result<bool> {
        Ok(self.open(path, OpenFlags::READ, opener).is_ok())
    }

    fn directory_exists(&self, _path: &str, _opener: &dyn FileOpener) -> Result<bool> {
        Ok(false)
    }

    /// `GetStatsIfExists`: from an open with `FILE_FLAGS_NULL_IF_NOT_EXISTS`.
    fn stats(&self, path: &str, opener: &dyn FileOpener) -> Result<Option<FileStats>> {
        Ok(file_info(path, &Self::params(opener))?.map(|info| FileStats {
            size: info.size,
            last_modified: info.last_modified,
            is_directory: false,
        }))
    }

    fn remove_file(&self, _path: &str, _opener: &dyn FileOpener) -> Result<()> {
        Err(Error::new(
            ErrorKind::NotImplemented,
            "HTTPFileSystem: RemoveFile is not implemented!",
        ))
    }

    fn create_directory(&self, _path: &str, _opener: &dyn FileOpener) -> Result<()> {
        Err(Error::new(
            ErrorKind::NotImplemented,
            "HTTPFileSystem: CreateDirectory is not implemented!",
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_server::TestServer;
    use pintail_common::file_system::NoOpener;
    use std::sync::atomic::Ordering;

    /// An opener of the settings given, the others at their defaults.
    struct Settings(Vec<(&'static str, &'static str)>);

    impl FileOpener for Settings {
        fn setting(&self, name: &str) -> Option<pintail_common::value::Value> {
            self.0
                .iter()
                .find(|(key, _)| *key == name)
                .map(|(_, value)| pintail_common::value::Value::varchar(*value))
        }
    }

    fn data() -> Vec<u8> {
        (0..100_000u32).map(|i| (i % 251) as u8).collect()
    }

    #[test]
    fn opens_with_head_and_reads_ranges() {
        let server = TestServer::start();
        server.put("f.bin", data());
        let fs = HttpFileSystem;
        assert!(fs.can_handle(&server.url("f.bin")));
        assert!(!fs.can_handle("/tmp/f.bin"));
        let file = fs.open(&server.url("f.bin"), OpenFlags::READ, &NoOpener).unwrap();
        assert_eq!(file.size().unwrap(), 100_000);
        assert_eq!(file.version_tag().unwrap(), "\"v1\"");
        assert_eq!(file.last_modified().unwrap(), Some(1_445_412_480_000_000));
        let mut buf = vec![0u8; 1000];
        assert_eq!(file.read_at(&mut buf, 5000).unwrap(), 1000);
        assert_eq!(buf, data()[5000..6000]);
        // at the end: as many as there are
        assert_eq!(file.read_at(&mut buf, 99_500).unwrap(), 500);
        assert_eq!(&buf[..500], &data()[99_500..]);
        assert_eq!(file.read_at(&mut buf, 100_000).unwrap(), 0);
        assert_eq!(server.behaviour.heads.load(Ordering::SeqCst), 1);
        assert_eq!(server.behaviour.gets.load(Ordering::SeqCst), 2);
        assert_eq!(server.behaviour.body_bytes.load(Ordering::SeqCst), 1500);
        assert!(!file.on_disk());
        assert!(file.write_at(b"x", 0).is_err());
    }

    #[test]
    fn a_missing_file_is_the_head_s_404() {
        let server = TestServer::start();
        let fs = HttpFileSystem;
        let url = server.url("none.parquet");
        let error = fs.open(&url, OpenFlags::READ, &NoOpener).err().unwrap();
        assert_eq!(
            error.to_string(),
            format!("HTTP Error: HTTP HEAD error on '{url}' (HTTP 404 Not Found)")
        );
        assert!(!fs.file_exists(&url, &NoOpener).unwrap());
        assert_eq!(fs.stats(&url, &NoOpener).unwrap(), None);
    }

    #[test]
    fn a_server_that_refuses_head_is_asked_for_a_range() {
        let server = TestServer::start();
        server.put("f.bin", data());
        server.behaviour.refuse_head.store(true, Ordering::SeqCst);
        let file = HttpFileSystem
            .open(&server.url("f.bin"), OpenFlags::READ, &NoOpener)
            .unwrap();
        assert_eq!(file.size().unwrap(), 100_000);
        let stats = HttpFileSystem.stats(&server.url("f.bin"), &NoOpener).unwrap().unwrap();
        assert_eq!((stats.size, stats.is_directory), (100_000, false));
    }

    #[test]
    fn a_server_that_ignores_ranges_sends_the_file_once() {
        let server = TestServer::start();
        server.put("f.bin", data());
        server.behaviour.ignore_ranges.store(true, Ordering::SeqCst);
        let file = HttpFileSystem
            .open(&server.url("f.bin"), OpenFlags::READ, &NoOpener)
            .unwrap();
        let mut buf = vec![0u8; 10];
        for offset in [0, 50_000, 99_990] {
            assert_eq!(file.read_at(&mut buf, offset).unwrap(), 10);
            assert_eq!(buf, data()[offset as usize..offset as usize + 10]);
        }
        assert_eq!(server.behaviour.gets.load(Ordering::SeqCst), 1);
    }

    #[test]
    fn failures_that_may_pass_are_retried_as_http_retries_says() {
        let server = TestServer::start();
        server.put("f.bin", data());
        let quick = Settings(vec![("http_retry_wait_ms", "1"), ("http_retries", "3")]);
        server.behaviour.fail_next.store(3, Ordering::SeqCst);
        let file = HttpFileSystem
            .open(&server.url("f.bin"), OpenFlags::READ, &quick)
            .unwrap();
        assert_eq!(file.size().unwrap(), 100_000);
        // HEAD fails four times (the first try and three retries), then the ranged GET it falls back to, as often
        server.behaviour.fail_next.store(8, Ordering::SeqCst);
        let error = HttpFileSystem
            .open(&server.url("f.bin"), OpenFlags::READ, &quick)
            .err()
            .unwrap();
        assert_eq!(
            error.to_string(),
            format!(
                "HTTP Error: HTTP GET error on '{}' (HTTP 503 Service Unavailable)",
                server.url("f.bin")
            )
        );
        let none = Settings(vec![("http_retries", "0")]);
        // without retries, one failure of each request is enough
        server.behaviour.fail_next.store(2, Ordering::SeqCst);
        assert!(
            HttpFileSystem
                .open(&server.url("f.bin"), OpenFlags::READ, &none)
                .is_err()
        );
        assert!(
            HttpFileSystem
                .open(&server.url("f.bin"), OpenFlags::READ, &none)
                .is_ok()
        );
    }

    #[test]
    fn a_closed_port_is_a_connection_error() {
        let port = std::net::TcpListener::bind("127.0.0.1:0")
            .unwrap()
            .local_addr()
            .unwrap()
            .port();
        let url = format!("http://127.0.0.1:{port}/f");
        let settings = Settings(vec![("http_retries", "0")]);
        let error = HttpFileSystem.open(&url, OpenFlags::READ, &settings).err().unwrap();
        assert!(
            error.to_string().contains(&format!("error for HTTP HEAD to '{url}'")),
            "{error}"
        );
    }

    #[test]
    fn globs_need_allow_asterisks_in_http_paths() {
        let error = HttpFileSystem.glob("http://x/*.parquet", &NoOpener).err().unwrap();
        assert!(
            error
                .to_string()
                .contains("Globs (`*`) for generic HTTP file is are not supported")
        );
        let allow = Settings(vec![("allow_asterisks_in_http_paths", "true")]);
        assert_eq!(
            HttpFileSystem.glob("http://x/*.parquet", &allow).unwrap(),
            vec!["http://x/*.parquet".to_string()]
        );
        assert_eq!(
            HttpFileSystem.glob("http://x/a.csv", &NoOpener).unwrap(),
            vec!["http://x/a.csv"]
        );
    }
}
