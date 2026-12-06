// Ported from cpp-baseline-httpfs/src/s3/s3_url.cpp and cpp-baseline/src/common/string_util.cpp (`URLEncode`, `URLDecode`), at
// the commit ../cpp-baseline pins (.github/config/extensions/httpfs.cmake) @ rust-port-baseline
//
//! An S3 URL taken apart (`ParsedS3Url`): its bucket and key, and the host and encoded path a request for it goes to,
//! path-style (`host/bucket/key`) or virtual-hosted (`bucket.host/key`). URL parameters (`?s3_region=...`) are
//! C++'s deprecated behaviour, off by default there: here, as there by default, a `?` is part of the key.

use super::auth::{AuthParams, UrlStyle};
use super::endpoint::Endpoint;
use pintail_common::{Error, ErrorKind, Result};

fn io(message: &str) -> Error {
    Error::new(ErrorKind::Io, message)
}

/// `StringUtil::URLEncode`: everything but `A-Za-z0-9_-~.` percent-encoded, and `/` too when `encode_slash`.
pub fn encode(input: &str, encode_slash: bool) -> String {
    const HEX: &[u8; 16] = b"0123456789ABCDEF";
    let mut result = String::with_capacity(input.len());
    for &b in input.as_bytes() {
        if b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-' | b'~' | b'.') || (b == b'/' && !encode_slash) {
            result.push(b as char);
        } else {
            result.push('%');
            result.push(HEX[usize::from(b >> 4)] as char);
            result.push(HEX[usize::from(b & 15)] as char);
        }
    }
    result
}

/// `StringUtil::URLDecode` with `+` as a space (`S3Url::Decode`).
pub fn decode(input: &str) -> Result<String> {
    let bytes = input.as_bytes();
    let mut result = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'+' => result.push(b' '),
            b'%' if i + 2 < bytes.len() && bytes[i + 1].is_ascii_hexdigit() && bytes[i + 2].is_ascii_hexdigit() => {
                let hex = std::str::from_utf8(&bytes[i + 1..i + 3]).expect("ascii");
                result.push(u8::from_str_radix(hex, 16).expect("hex"));
                i += 2;
            }
            b => result.push(b),
        }
        i += 1;
    }
    String::from_utf8(result).map_err(|_| {
        Error::new(
            ErrorKind::InvalidInput,
            format!("Failed to decode string \"{input}\" using URL decoding - decoded value is invalid UTF8"),
        )
    })
}

/// `ParsedS3Url`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParsedUrl {
    /// the scheme, as `s3://`
    pub prefix: String,
    pub bucket: String,
    /// the key, without its leading slash
    pub key: String,
    /// the host and port requests go to
    pub host: String,
    /// the encoded path of the object
    pub encoded_path: String,
    /// the encoded path of the bucket (listing), ending in `/`
    pub encoded_bucket_path: String,
    pub use_ssl: bool,
}

impl ParsedUrl {
    /// `S3Url::Parse`.
    pub fn parse(url: &str, params: &AuthParams) -> Result<Self> {
        let prefix = params.route.prefix.to_string();
        let start = url.find("//").map_or(0, |at| at + 2);
        let Some(slash) = url[start..].find('/').map(|at| at + start) else {
            return Err(io("URL needs to contain a '/' after the host"));
        };
        let bucket = url[start..slash].to_string();
        if bucket.is_empty() {
            return Err(io("URL needs to contain a bucket name"));
        }
        // with URL parameters off, the rest is the key, a `?` and all
        let key = url[slash..].to_string();
        if key.is_empty() {
            return Err(io("URL needs to contain key"));
        }
        let endpoint = &params.endpoint;
        let mut host = endpoint.authority();
        // the base path, encoded except for the escapes it already has
        let mut encoded_path = String::new();
        let base = endpoint.base_path();
        let mut chars = base.char_indices();
        while let Some((i, c)) = chars.next() {
            if c == '%' && i + 2 < base.len() {
                encoded_path += &base[i..i + 3];
                chars.nth(1);
            } else {
                encoded_path += &encode(c.encode_utf8(&mut [0; 4]), false);
            }
        }
        let vhost = params.style == UrlStyle::VirtualHosted;
        if vhost && endpoint.is_ipv6() {
            return Err(Error::new(
                ErrorKind::InvalidInput,
                "IPv6 S3 endpoints require path-style URLs",
            ));
        }
        // a bucket with a period cannot be a host name over TLS: path style instead
        let use_path = params.style == UrlStyle::Path || (vhost && endpoint.uses_ssl() && bucket.contains('.'));
        if use_path {
            encoded_path += "/";
            encoded_path += &encode(&bucket, false);
        } else {
            host = Endpoint::parse(&format!("{bucket}.{host}"), endpoint.uses_ssl())?.authority();
        }
        let encoded_bucket_path = if encoded_path.is_empty() {
            "/".to_string()
        } else {
            format!("{encoded_path}/")
        };
        encoded_path += &encode(&key, false);
        Ok(Self {
            prefix,
            bucket,
            key: key[1..].to_string(),
            host,
            encoded_path,
            encoded_bucket_path,
            use_ssl: endpoint.uses_ssl(),
        })
    }

    fn http_url(&self, path: &str, query: &str) -> String {
        let scheme = if self.use_ssl { "https" } else { "http" };
        let mut url = format!("{scheme}://{}{path}", self.host);
        if !query.is_empty() {
            url += "?";
            url += query;
        }
        url
    }

    /// `GetHTTPUrl`: the object's URL.
    pub fn object_url(&self, query: &str) -> String {
        self.http_url(&self.encoded_path, query)
    }

    /// `GetBucketHTTPUrl`: the bucket's URL, for listing.
    pub fn bucket_url(&self, query: &str) -> String {
        self.http_url(&self.encoded_bucket_path, query)
    }
}

/// `S3RequestQuery`: parameters encoded and sorted, as sent and as signed.
pub fn query(parameters: &[(&str, &str)]) -> String {
    let mut encoded: Vec<(String, String)> = parameters
        .iter()
        .map(|(name, value)| (encode(name, true), encode(value, true)))
        .collect();
    encoded.sort();
    encoded
        .iter()
        .map(|(name, value)| format!("{name}={value}"))
        .collect::<Vec<_>>()
        .join("&")
}

#[cfg(test)]
mod tests {
    use super::super::auth::tests_support::settings;
    use super::*;

    #[test]
    fn encodes_as_cpp() {
        assert_eq!(encode("a b/c+d~e", false), "a%20b/c%2Bd~e");
        assert_eq!(encode("a/b", true), "a%2Fb");
        assert_eq!(decode("a%20b+c%2F").unwrap(), "a b c/");
        assert_eq!(
            query(&[("prefix", "a/b c"), ("list-type", "2")]),
            "list-type=2&prefix=a%2Fb%20c"
        );
    }

    #[test]
    fn urls_are_addressed_by_style() {
        let path = settings(&[("s3_endpoint", "http://localhost:9000/base"), ("s3_url_style", "path")]);
        let url = ParsedUrl::parse("s3://bucket/dir/a b.parquet", &path).unwrap();
        assert_eq!((url.bucket.as_str(), url.key.as_str()), ("bucket", "dir/a b.parquet"));
        assert_eq!(
            url.object_url(""),
            "http://localhost:9000/base/bucket/dir/a%20b.parquet"
        );
        assert_eq!(
            url.bucket_url("list-type=2"),
            "http://localhost:9000/base/bucket/?list-type=2"
        );
        let vhost = settings(&[("s3_endpoint", "minio.local:9000"), ("s3_use_ssl", "false")]);
        let url = ParsedUrl::parse("s3://bucket/k?x", &vhost).unwrap();
        assert_eq!(url.object_url(""), "http://bucket.minio.local:9000/k%3Fx");
        // a dotted bucket over TLS goes path-style
        let tls = settings(&[("s3_endpoint", "minio.local")]);
        let url = ParsedUrl::parse("s3://my.bucket/k", &tls).unwrap();
        assert_eq!(url.object_url(""), "https://minio.local/my.bucket/k");
        for (path, error) in [
            ("s3://bucket", "URL needs to contain a '/' after the host"),
            ("s3:///k", "URL needs to contain a bucket name"),
        ] {
            assert_eq!(
                ParsedUrl::parse(path, &tls).err().unwrap().to_string(),
                format!("IO Error: {error}")
            );
        }
    }
}
