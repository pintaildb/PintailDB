// Ported from cpp-baseline-httpfs/src/s3/s3fs.cpp, s3_request.cpp (`S3FileSystem::HeadRequest`, `GetRangeRequest`,
// `S3RequestExecutor::Run`'s region correction, `S3RequestUtil::GetError`) and s3_list.cpp (`S3GlobResult`,
// `AWSListObjectV2`), at the commit ../cpp-baseline pins (.github/config/extensions/httpfs.cmake) @ rust-port-baseline
//
//! [`S3FileSystem`]: `s3://`, `s3a://`, `s3n://`, `gcs://`, `gs://` and `r2://` files, read-only (writes are step 4e).
//! Each request is signed with the credentials of the best secret for the path, or the `s3_*` settings, or the
//! environment (`AWS_ACCESS_KEY_ID`, ...), and is sent to the endpoint those name. A file is opened with a HEAD request
//! (a ranged GET where HEAD fails other than with 404) and read with range requests. A glob lists the bucket from the
//! pattern's prefix up to its first wildcard (`ListObjectsV2`) and matches the keys a path segment at a time, `**`
//! spanning segments. A request S3 answers with another region (301 or 400 naming it) is sent once more there.
//!
//! Differences from C++, for now: no URL parameters (`s3_enable_deprecated_url_parameters`; off by default in C++
//! too), no `s3_url_scheme_aliases`, object versions (`s3_version_id_pinning`), SSE-C keys, credential refresh or
//! `extra_http_headers`; a glob lists flat, without C++'s per-directory strategy, and its results are not given the
//! sizes the listing had, so opening each one asks HEAD; S3's retryable error codes in 4xx answers are not retried.

pub mod auth;
pub mod endpoint;
pub mod url;
pub mod xml;

use crate::client::{self, HttpParams, Method, RequestError, Response};
use crate::{FileInfo, HttpFileSystem, status_message};
use auth::AuthParams;
use bytes::Bytes;
use parking_lot::Mutex;
use pintail_common::file_system::{FileHandle, FileOpener, FileStats, FileSystem, OpenFlags, glob_match};
use pintail_common::{Error, ErrorKind, Result};
use url::ParsedUrl;

/// `S3RequestTarget`: what a request is for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Operation {
    /// HEAD of an object (`checking`)
    Head,
    /// GET of an object (`reading`)
    Get,
    /// GET of the bucket (`listing`)
    List,
}

impl Operation {
    fn method(self) -> Method {
        match self {
            Self::Head => Method::Head,
            Self::Get | Self::List => Method::Get,
        }
    }

    /// `S3RequestOperationInfo::description`.
    fn description(self) -> &'static str {
        match self {
            Self::Head => "checking",
            Self::Get => "reading",
            Self::List => "listing",
        }
    }
}

/// `S3RequestUtil::GetError`: a response whose status is not what the request needed, with what S3 said of it.
fn status_error(params: &AuthParams, response: &Response, operation: Operation, display_url: &str) -> Error {
    let mut extra = xml::error_details(&String::from_utf8_lossy(&response.body));
    if response.status == 400 {
        extra += &params.bad_request_error();
    }
    if response.status == 401 || response.status == 403 {
        extra += &params.auth_error();
    }
    Error::new(
        ErrorKind::Http,
        format!(
            "HTTP {} error {} '{display_url}' (HTTP {} {}){extra}",
            operation.method().name(),
            operation.description(),
            response.status,
            status_message(response.status)
        ),
    )
}

/// The error of a request that got no response.
fn request_error(error: RequestError, method: Method, display_url: &str) -> Error {
    Error::new(
        ErrorKind::Io,
        format!("{} error for HTTP {} to '{display_url}'", error.0, method.name()),
    )
}

/// `GetRegionRedirect`: the region a 301 or 400 names (its `x-amz-bucket-region`, or its error body's `Region`), if
/// it is not the one the request was signed for.
fn region_redirect(response: &Response, params: &AuthParams) -> Option<String> {
    if response.status != 301 && response.status != 400 {
        return None;
    }
    let region = match response.header("x-amz-bucket-region") {
        Some(region) if !region.is_empty() => region.to_string(),
        _ => xml::parse_error(&String::from_utf8_lossy(&response.body))?.region,
    };
    (!region.is_empty() && region != params.region).then_some(region)
}

/// A client's requests of one S3 path: its parameters, which a region S3 names corrects for the requests after.
#[derive(Debug)]
struct Requester {
    params: Mutex<AuthParams>,
    http: HttpParams,
}

impl Requester {
    fn new(path: &str, opener: &dyn FileOpener) -> Result<Self> {
        Ok(Self {
            params: Mutex::new(AuthParams::resolve(path, opener)?),
            http: HttpFileSystem::params(opener),
        })
    }

    fn params(&self) -> AuthParams {
        self.params.lock().clone()
    }

    /// `S3RequestExecutor::Run`: `operation` of the S3 URL `url`, signed, sent once more in the region S3 names.
    fn send(
        &self,
        url: &str,
        operation: Operation,
        query: &[(&str, &str)],
        extra: &[(String, String)],
    ) -> Result<Response> {
        let method = operation.method();
        let mut corrected = false;
        loop {
            let params = self.params();
            let parsed = ParsedUrl::parse(url, &params)?;
            let query = url::query(query);
            let (http_url, path) = match operation {
                Operation::List => (parsed.bucket_url(&query), &parsed.encoded_bucket_path),
                _ => (parsed.object_url(&query), &parsed.encoded_path),
            };
            let mut headers = auth::create_headers(
                &params,
                &auth::Request {
                    method: method.name(),
                    host: &parsed.host,
                    path,
                    query: &query,
                    stamps: None,
                },
            );
            headers.extend_from_slice(extra);
            let response = client::request(method, &http_url, &headers, &self.http).map_err(|error| {
                let display = if operation == Operation::List {
                    url.trim_end_matches('/')
                } else {
                    url
                };
                request_error(error, method, display)
            })?;
            if !corrected && let Some(region) = region_redirect(&response, &params) {
                *self.params.lock() = params.with_region(&region)?;
                corrected = true;
                continue;
            }
            return Ok(response);
        }
    }

    /// `HTTPFileHandle::RequestFileInfo` and `RetryFileInfoWithRange` of an S3 file: what S3 says of `url`, `None`
    /// when it has no such object and `missing_is_none`.
    fn file_info(&self, url: &str, missing_is_none: bool) -> Result<Option<FileInfo>> {
        let head = self.send(url, Operation::Head, &[], &[])?;
        if head.status == 200 {
            return Ok(Some(FileInfo::from_response(&head, false)));
        }
        if head.status == 404 && missing_is_none {
            return Ok(None);
        }
        if head.status == 404 || head.status == 301 {
            return Err(status_error(&self.params(), &head, Operation::Head, url));
        }
        let range = [("Range".to_string(), "bytes=0-1".to_string())];
        let get = self.send(url, Operation::Get, &[], &range)?;
        match get.status {
            206 | 202 => Ok(Some(FileInfo::from_response(&get, false))),
            200 => Ok(Some(FileInfo::from_response(&get, true))),
            404 if missing_is_none => Ok(None),
            _ => Err(status_error(&self.params(), &get, Operation::Get, url)),
        }
    }

    /// `AWSListObjectV2::Request`: a page of the keys under `prefix`, flat.
    fn list(&self, url: &str, prefix: &str, continuation_token: &str) -> Result<xml::Listing> {
        let mut query = vec![("encoding-type", "url"), ("list-type", "2"), ("prefix", prefix)];
        if !continuation_token.is_empty() {
            query.push(("continuation-token", continuation_token));
        }
        let response = self.send(url, Operation::List, &query, &[])?;
        if response.status != 200 {
            return Err(status_error(&self.params(), &response, Operation::List, url));
        }
        xml::parse_listing(&String::from_utf8_lossy(&response.body))
            .ok_or_else(|| Error::new(ErrorKind::Io, format!("Malformed S3 list response for \"{url}\"")))
    }
}

/// `S3FileHandle`: an open S3 object.
#[derive(Debug)]
struct S3File {
    url: String,
    requester: Requester,
    info: FileInfo,
    /// the whole object, once S3 sent it all
    whole: Mutex<Option<Bytes>>,
}

fn copy(data: &[u8], buf: &mut [u8], offset: u64) -> usize {
    let start = usize::try_from(offset).unwrap_or(usize::MAX).min(data.len());
    let count = buf.len().min(data.len() - start);
    buf[..count].copy_from_slice(&data[start..start + count]);
    count
}

impl FileHandle for S3File {
    fn path(&self) -> &str {
        &self.url
    }

    /// `S3FileSystem::GetRangeRequest`.
    fn read_at(&self, buf: &mut [u8], offset: u64) -> Result<usize> {
        if offset >= self.info.size || buf.is_empty() {
            return Ok(0);
        }
        let len = buf
            .len()
            .min(usize::try_from(self.info.size - offset).unwrap_or(usize::MAX));
        if let Some(whole) = &*self.whole.lock() {
            return Ok(copy(whole, &mut buf[..len], offset));
        }
        let end = offset + len as u64 - 1;
        let range = [("Range".to_string(), format!("bytes={offset}-{end}"))];
        let response = self.requester.send(&self.url, Operation::Get, &[], &range)?;
        match response.status {
            206 | 202 => Ok(copy(&response.body, &mut buf[..len], 0)),
            200 => {
                let read = copy(&response.body, &mut buf[..len], offset);
                *self.whole.lock() = Some(response.body);
                Ok(read)
            }
            _ => Err(status_error(
                &self.requester.params(),
                &response,
                Operation::Get,
                &self.url,
            )),
        }
    }

    fn write_at(&self, _buf: &[u8], _offset: u64) -> Result<()> {
        Err(Error::new(
            ErrorKind::NotImplemented,
            "Writing to S3 files is not implemented yet",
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
        Ok(())
    }

    fn truncate(&self, _len: u64) -> Result<()> {
        Err(Error::new(
            ErrorKind::NotImplemented,
            "S3FileSystem: Truncate is not implemented!",
        ))
    }

    fn on_disk(&self) -> bool {
        false
    }
}

/// `Match` of s3_list.cpp: whether `key`'s segments match `pattern`'s, `**` matching any number of them.
fn segments_match(key: &[&str], pattern: &[&str]) -> bool {
    match (key.split_first(), pattern.split_first()) {
        (_, Some((&"**", rest))) => rest.is_empty() || (0..key.len()).any(|skip| segments_match(&key[skip..], rest)),
        (Some((first, key_rest)), Some((pattern_first, pattern_rest))) => {
            glob_match(first.as_bytes(), pattern_first.as_bytes()) && segments_match(key_rest, pattern_rest)
        }
        (None, None) => true,
        _ => false,
    }
}

/// `S3FileSystem`.
#[derive(Debug, Default)]
pub struct S3FileSystem;

impl FileSystem for S3FileSystem {
    fn name(&self) -> &str {
        "S3FileSystem"
    }

    /// `S3FileSystem::CanHandleFile`.
    fn can_handle(&self, path: &str) -> bool {
        auth::match_scheme(path).is_some()
    }

    fn open(&self, path: &str, flags: OpenFlags, opener: &dyn FileOpener) -> Result<Box<dyn FileHandle>> {
        if flags.write || flags.append || flags.create || flags.create_new {
            return Err(Error::new(
                ErrorKind::NotImplemented,
                "Writing to S3 files is not implemented yet",
            ));
        }
        let requester = Requester::new(path, opener)?;
        let mut info = requester
            .file_info(path, false)?
            .expect("a missing object is an error here");
        let whole = info.body.take();
        Ok(Box::new(S3File {
            url: path.to_string(),
            requester,
            info,
            whole: Mutex::new(whole),
        }))
    }

    /// `S3GlobResult`: the objects whose keys match `pattern`, in key order.
    fn glob(&self, pattern: &str, opener: &dyn FileOpener) -> Result<Vec<String>> {
        let requester = Requester::new(pattern, opener)?;
        let params = requester.params();
        // in compatibility mode a glob character is part of the key
        if params.compatibility_mode {
            return Ok(vec![pattern.to_string()]);
        }
        let parsed = ParsedUrl::parse(pattern, &params)?;
        let Some(first_wildcard) = pattern.find(['*', '[', '\\']) else {
            return Ok(vec![pattern.to_string()]);
        };
        let shared_path = &pattern[..first_wildcard];
        let prefix = ParsedUrl::parse(shared_path, &params)?.key;
        let pattern_segments: Vec<&str> = parsed.key.split('/').collect();
        let mut result = Vec::new();
        let mut token = String::new();
        loop {
            let page = requester.list(shared_path, &prefix, &token)?;
            for object in &page.objects {
                let key = url::decode(&object.key).map_err(|error| {
                    Error::new(
                        ErrorKind::Io,
                        format!("Malformed S3 list response for key \"{}\": {error}", object.key),
                    )
                })?;
                if key.ends_with('/') {
                    continue;
                }
                let segments: Vec<&str> = key.split('/').collect();
                if segments_match(&segments, &pattern_segments) {
                    result.push(format!("{}{}/{key}", parsed.prefix, parsed.bucket));
                }
            }
            if page.continuation_token.is_empty() {
                break;
            }
            token = page.continuation_token;
        }
        Ok(result)
    }

    /// `HTTPFileSystem::FileExists`: whether S3 has the object.
    fn file_exists(&self, path: &str, opener: &dyn FileOpener) -> Result<bool> {
        Ok(self.stats(path, opener)?.is_some())
    }

    /// `S3FileSystem::DirectoryExists`: object storage has every directory.
    fn directory_exists(&self, _path: &str, _opener: &dyn FileOpener) -> Result<bool> {
        Ok(true)
    }

    fn stats(&self, path: &str, opener: &dyn FileOpener) -> Result<Option<FileStats>> {
        let requester = Requester::new(path, opener)?;
        Ok(requester.file_info(path, true)?.map(|info| FileStats {
            size: info.size,
            last_modified: info.last_modified,
            is_directory: false,
        }))
    }

    fn remove_file(&self, _path: &str, _opener: &dyn FileOpener) -> Result<()> {
        Err(Error::new(
            ErrorKind::NotImplemented,
            "Removing S3 files is not implemented yet",
        ))
    }

    fn create_directory(&self, _path: &str, _opener: &dyn FileOpener) -> Result<()> {
        // `S3FileSystem::CreateDirectory`: nothing to make
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keys_match_by_segment() {
        let m = |key: &str, pattern: &str| {
            segments_match(
                &key.split('/').collect::<Vec<_>>(),
                &pattern.split('/').collect::<Vec<_>>(),
            )
        };
        assert!(m("a/b.csv", "a/*.csv"));
        assert!(!m("a/b/c.csv", "a/*.csv"));
        assert!(m("a/b/c.csv", "a/**/*.csv"));
        assert!(m("a/c.csv", "a/**/*.csv"));
        assert!(m("a/b/c/d", "a/**"));
        assert!(!m("b/c.csv", "a/**"));
        assert!(m("x1.parquet", "x[0-9].parquet"));
    }
}
