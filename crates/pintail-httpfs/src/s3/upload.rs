// Ported from cpp-baseline-httpfs/src/s3/s3_upload_session.cpp (`S3UploadSession`), s3_settings.cpp (`S3UploadConfig`,
// `S3UploadSizing`) and s3_provider.cpp (`S3MultipartUploadPolicy`), at the commit ../cpp-baseline pins
// (.github/config/extensions/httpfs.cmake) @ rust-port-baseline
//
//! An object written to S3 from its start (`S3UploadSession`). Writes come in order; they fill a buffered part, and a
//! part that is full goes up as a part of a multipart upload, which the first such part starts (`POST ?uploads`).
//! Closing the file puts the whole object in one PUT when it never filled a part, and otherwise sends the last part
//! and completes the upload. A failure is the upload's from then on; one whose outcome S3 knows (a status, not a
//! connection lost on a POST) aborts the multipart upload, so that no parts are left behind, as does a file dropped
//! without being closed (a failed COPY).
//!
//! The part sizes are C++'s: `s3_uploader_max_filesize` (80GB) and `s3_uploader_max_parts_per_file` (10000) choose
//! them, starting at 5 MiB and doubling eleven times over the parts (`PART_SIZE_TIERS`), or for R2 fixed at 8 MiB or
//! more. Unlike C++, parts go up one at a time, from the thread that writes.

use super::{Operation, Requester, status_error, xml};
use crate::client;
use bytes::Bytes;
use pintail_common::{Error, ErrorKind, Result};

const KIB: u64 = 1024;
const MIB: u64 = 1024 * KIB;
const GIB: u64 = 1024 * MIB;
/// `Storage::DEFAULT_BLOCK_SIZE + DEFAULT_BLOCK_HEADER_SIZE`: adaptive part sizes are multiples of it.
const BLOCK_SIZE: u64 = 256 * KIB;
/// `S3UploadConfig::PART_SIZE_TIERS`.
const PART_SIZE_TIERS: u64 = 11;
/// `S3UploadConfig::DEFAULT_MAX_FILESIZE`.
pub const DEFAULT_MAX_FILESIZE: u64 = 80_000_000_000;
/// `S3UploadConfig::DEFAULT_MAX_PARTS_PER_FILE`.
pub const DEFAULT_MAX_PARTS_PER_FILE: u64 = 10_000;

/// `S3MultipartPartSizeStrategy`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Strategy {
    /// parts grow, doubling over tiers of parts
    Adaptive,
    /// every part the same size (R2)
    Fixed,
}

/// `S3MultipartUploadPolicy`: what a provider allows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Policy {
    strategy: Strategy,
    minimum_part_size: u64,
    maximum_part_size: u64,
    maximum_part_count: u64,
    maximum_object_size: Option<u64>,
}

impl Policy {
    /// `S3Provider::GetMultipartUploadPolicy`: R2's for the R2 profile, AWS's otherwise.
    pub fn for_provider(r2: bool) -> Self {
        if r2 {
            Self {
                strategy: Strategy::Fixed,
                minimum_part_size: 8 * MIB,
                maximum_part_size: 5 * GIB - 5 * MIB,
                maximum_part_count: 10_000,
                maximum_object_size: Some(5 * 1024 * GIB - 5 * GIB),
            }
        } else {
            Self {
                strategy: Strategy::Adaptive,
                minimum_part_size: 5 * MIB,
                maximum_part_size: 5 * GIB,
                maximum_part_count: 10_000,
                maximum_object_size: None,
            }
        }
    }
}

/// `S3UploadConfig`: how big an upload may get, and its parts.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Config {
    pub max_file_size: u64,
    pub max_parts: u64,
    strategy: Strategy,
    initial_part_size: u64,
    maximum_part_size: u64,
    growth_interval: u64,
}

/// `S3UploadSizing::PartSize`: the initial size doubled once for each `growth_interval` parts done.
fn part_size(initial: u64, growth_interval: u64, completed_parts: u64, maximum: u64) -> u64 {
    let mut result = initial;
    let mut doublings = completed_parts / growth_interval;
    while doublings > 0 && result < maximum {
        result = if result > maximum / 2 { maximum } else { result * 2 };
        doublings -= 1;
    }
    result
}

/// `S3UploadSizing::ScheduleCovers`: whether parts that start at `initial` reach `max_file_size` within `max_parts`.
fn schedule_covers(initial: u64, max_file_size: u64, max_parts: u64, growth_interval: u64, maximum: u64) -> bool {
    let mut capacity = 0u64;
    let mut completed = 0u64;
    while completed < max_parts {
        let size = part_size(initial, growth_interval, completed, maximum);
        let parts_at_size = growth_interval.min(max_parts - completed);
        if size > (max_file_size - capacity.min(max_file_size)) / parts_at_size {
            return true;
        }
        capacity += size * parts_at_size;
        if capacity >= max_file_size {
            return true;
        }
        completed += parts_at_size;
    }
    false
}

impl Config {
    /// `S3UploadConfig::Create`.
    pub fn new(max_file_size: u64, max_parts: u64, policy: Policy) -> Result<Self> {
        let invalid = |message: String| Error::new(ErrorKind::InvalidInput, message);
        if max_file_size == 0 {
            return Err(invalid("s3_uploader_max_filesize must be greater than zero".into()));
        }
        if max_parts == 0 || max_parts > policy.maximum_part_count {
            return Err(invalid(format!(
                "s3_uploader_max_parts_per_file must be between 1 and {}",
                policy.maximum_part_count
            )));
        }
        let required_part_size = max_file_size.div_ceil(max_parts);
        if required_part_size > policy.maximum_part_size {
            return Err(invalid(
                "s3_uploader_max_filesize exceeds the size supported by s3_uploader_max_parts_per_file".into(),
            ));
        }
        if policy
            .maximum_object_size
            .is_some_and(|maximum| max_file_size > maximum)
        {
            return Err(invalid(
                "s3_uploader_max_filesize exceeds the provider's maximum object size".into(),
            ));
        }
        let mut result = Self {
            max_file_size,
            max_parts,
            strategy: policy.strategy,
            initial_part_size: 0,
            maximum_part_size: policy.maximum_part_size,
            growth_interval: 0,
        };
        if policy.strategy == Strategy::Fixed {
            // `FixedPartSize`: the minimum doubled until it holds a part of the largest file
            let mut size = policy.minimum_part_size;
            while size < required_part_size && size <= policy.maximum_part_size / 2 {
                size *= 2;
            }
            result.initial_part_size = if size >= required_part_size {
                size
            } else {
                policy.maximum_part_size
            };
            return Ok(result);
        }
        result.growth_interval = max_parts.div_ceil(PART_SIZE_TIERS);
        // `InitialPartSize`: the smallest block multiple whose schedule covers the largest file
        let (mut lower, mut upper) = (
            policy.minimum_part_size / BLOCK_SIZE,
            policy.maximum_part_size / BLOCK_SIZE,
        );
        while lower < upper {
            let middle = lower + (upper - lower) / 2;
            if schedule_covers(
                middle * BLOCK_SIZE,
                max_file_size,
                max_parts,
                result.growth_interval,
                policy.maximum_part_size,
            ) {
                upper = middle;
            } else {
                lower = middle + 1;
            }
        }
        result.initial_part_size = lower * BLOCK_SIZE;
        Ok(result)
    }

    /// `TargetPartSize`: the size of the part after `reserved_parts`.
    fn target_part_size(&self, reserved_parts: u64) -> u64 {
        match self.strategy {
            Strategy::Fixed => self.initial_part_size,
            Strategy::Adaptive => part_size(
                self.initial_part_size,
                self.growth_interval,
                reserved_parts,
                self.maximum_part_size,
            ),
        }
    }

    /// `DirectPartSize`: a part taken straight from a write of `remaining` bytes, at least a whole target part.
    fn direct_part_size(&self, reserved_parts: u64, remaining: u64) -> u64 {
        match self.strategy {
            Strategy::Fixed => self.target_part_size(reserved_parts),
            Strategy::Adaptive => remaining.min(self.maximum_part_size),
        }
    }
}

/// `FailureDisposition`: whether S3 knows what became of a failed request.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Disposition {
    /// the multipart upload can be aborted
    Definitive,
    /// a POST got no answer, or one that could not be read: aborting could undo what S3 did, so the upload is left
    Ambiguous,
}

fn io(message: String) -> Error {
    Error::new(ErrorKind::Io, message)
}

/// `S3UploadSession`.
#[derive(Debug)]
pub struct Upload {
    url: String,
    config: Config,
    next_offset: u64,
    /// the part being filled, and the size it is filled to
    buffered: Option<(Vec<u8>, u64)>,
    /// the ETag of each part sent so far
    etags: Vec<String>,
    upload_id: Option<String>,
    /// the first failure, which every call after gives
    failure: Option<Error>,
    finished: bool,
}

impl Upload {
    pub fn new(url: &str, config: Config) -> Self {
        Self {
            url: url.to_string(),
            config,
            next_offset: 0,
            buffered: None,
            etags: Vec::new(),
            upload_id: None,
            failure: None,
            finished: false,
        }
    }

    /// The bytes written so far.
    pub fn written(&self) -> u64 {
        self.next_offset
    }

    fn check_active(&self) -> Result<()> {
        if let Some(failure) = &self.failure {
            return Err(failure.clone());
        }
        if self.finished {
            return Err(io("Cannot write to a finalized S3 upload".into()));
        }
        Ok(())
    }

    /// `ReservePart`: the number of the next part, within the parts allowed.
    fn reserve_part(&mut self) -> Result<u64> {
        if self.etags.len() as u64 >= self.config.max_parts {
            return Err(io(format!(
                "S3 upload exceeds the configured maximum of {} multipart parts",
                self.config.max_parts
            )));
        }
        self.etags.push(String::new());
        Ok(self.etags.len() as u64)
    }

    /// `S3UploadSession::Write`: `data` at `offset`, which must be where the last write ended.
    pub(super) fn write(&mut self, requester: &Requester, data: &[u8], offset: u64) -> Result<()> {
        self.check_active()?;
        let result = self.prepare_and_send(requester, data, offset);
        result.map_err(|(error, disposition)| self.fail(requester, error, disposition))
    }

    /// `PrepareWrite`, then each part it filled sent.
    fn prepare_and_send(
        &mut self,
        requester: &Requester,
        data: &[u8],
        offset: u64,
    ) -> std::result::Result<(), (Error, Disposition)> {
        let definitive = |error| (error, Disposition::Definitive);
        if offset != self.next_offset {
            return Err(definitive(io(format!(
                "S3 writes must be sequential: expected offset {}, got {offset}",
                self.next_offset
            ))));
        }
        let size = data.len() as u64;
        if size > self.config.max_file_size - self.next_offset {
            return Err(definitive(io(format!(
                "S3 upload exceeds the configured maximum file size of {} bytes",
                self.config.max_file_size
            ))));
        }
        let mut parts: Vec<(u64, Bytes)> = Vec::new();
        let mut input = 0usize;
        if !data.is_empty()
            && let Some((mut buffer, capacity)) = self.buffered.take()
        {
            if buffer.len() as u64 == capacity {
                parts.push((self.reserve_part().map_err(definitive)?, Bytes::from(buffer)));
            } else {
                let copied = (capacity - buffer.len() as u64).min(size) as usize;
                buffer.extend_from_slice(&data[..copied]);
                input = copied;
                if buffer.len() as u64 == capacity && input < data.len() {
                    parts.push((self.reserve_part().map_err(definitive)?, Bytes::from(buffer)));
                } else {
                    self.buffered = Some((buffer, capacity));
                }
            }
        }
        while input < data.len() {
            let remaining = (data.len() - input) as u64;
            let reserved = self.etags.len() as u64;
            let target = self.config.target_part_size(reserved);
            let buffer = if reserved == 0 {
                remaining <= target
            } else {
                remaining < target
            };
            if buffer {
                let mut part = Vec::with_capacity(target as usize);
                part.extend_from_slice(&data[input..]);
                self.buffered = Some((part, target));
                break;
            }
            let direct = self.config.direct_part_size(reserved, remaining) as usize;
            let number = self.reserve_part().map_err(definitive)?;
            parts.push((number, Bytes::copy_from_slice(&data[input..input + direct])));
            input += direct;
        }
        self.next_offset += size;
        for (number, body) in parts {
            self.upload_part(requester, number, body)?;
        }
        Ok(())
    }

    /// `EnsureMultipartUpload`: the upload's ID, starting it the first time.
    fn ensure_multipart_upload(&mut self, requester: &Requester) -> std::result::Result<String, (Error, Disposition)> {
        if let Some(id) = &self.upload_id {
            return Ok(id.clone());
        }
        let url = &self.url;
        let ambiguous = |what: &str| {
            (
                io(format!(
                    "S3 multipart upload initialization for \"{url}\" {what}; the request was not retried and cannot \
                     be aborted without an upload ID"
                )),
                Disposition::Ambiguous,
            )
        };
        let response = requester
            .try_send(url, Operation::CreateMultipart, &[("uploads", "")], &[], Bytes::new())
            .map_err(|error| (error, Disposition::Definitive))?
            .map_err(|_| ambiguous("has an unknown outcome because the response was not received"))?;
        if !(200..300).contains(&response.status) {
            return Err((
                status_error(&requester.params(), &response, Operation::CreateMultipart, url),
                Disposition::Definitive,
            ));
        }
        match xml::parse_upload_response(&String::from_utf8_lossy(&response.body)) {
            None => Err(ambiguous("returned malformed XML")),
            Some(xml::UploadResponse::Initiated(id)) => {
                self.upload_id = Some(id.clone());
                Ok(id)
            }
            Some(_) => Err(ambiguous("returned an unrecognized response")),
        }
    }

    /// `RunUploadRequest`: a PUT, with C++'s error when no answer came.
    fn put(
        &self,
        requester: &Requester,
        operation: Operation,
        query: &[(&str, &str)],
        body: Bytes,
    ) -> std::result::Result<client::Response, (Error, Disposition)> {
        requester
            .try_send(&self.url, operation, query, &[], body)
            .map_err(|error| (error, Disposition::Definitive))?
            .map_err(|error| {
                (
                    io(format!(
                        "S3 upload request for \"{}\" could not be completed: {}",
                        self.url, error.0
                    )),
                    Disposition::Definitive,
                )
            })
    }

    /// `UploadPart`: part `number`, whose ETag is kept for the completion.
    fn upload_part(
        &mut self,
        requester: &Requester,
        number: u64,
        body: Bytes,
    ) -> std::result::Result<(), (Error, Disposition)> {
        let upload_id = self.ensure_multipart_upload(requester)?;
        let number_text = number.to_string();
        let response = self.put(
            requester,
            Operation::UploadPart,
            &[("partNumber", &number_text), ("uploadId", &upload_id)],
            body,
        )?;
        if response.status != 200 {
            return Err((
                status_error(&requester.params(), &response, Operation::UploadPart, &self.url),
                Disposition::Definitive,
            ));
        }
        let etag = response.header("ETag").unwrap_or_default();
        if etag.is_empty() {
            return Err((
                io("Unexpected response when uploading to S3".into()),
                Disposition::Definitive,
            ));
        }
        self.etags[number as usize - 1] = etag.to_string();
        Ok(())
    }

    /// `CompleteMultipartUpload`.
    fn complete(&self, requester: &Requester) -> std::result::Result<(), (Error, Disposition)> {
        let upload_id = self.upload_id.as_deref().unwrap_or_default();
        if self.etags.iter().any(String::is_empty) {
            return Err((
                io("S3 multipart upload is missing a completed part".into()),
                Disposition::Definitive,
            ));
        }
        let url = &self.url;
        let ambiguous = |what: &str| {
            (
                io(format!(
                    "S3 multipart upload completion for \"{url}\" {what}; the request was not retried or aborted"
                )),
                Disposition::Ambiguous,
            )
        };
        let body = xml::complete_multipart_upload(&self.etags);
        let response = requester
            .try_send(
                url,
                Operation::CompleteMultipart,
                &[("uploadId", upload_id)],
                &[],
                Bytes::from(body),
            )
            .map_err(|error| (error, Disposition::Definitive))?
            .map_err(|_| ambiguous("has an unknown outcome because the response was not received"))?;
        if !(200..300).contains(&response.status) {
            return Err((
                status_error(&requester.params(), &response, Operation::CompleteMultipart, url),
                Disposition::Definitive,
            ));
        }
        match xml::parse_upload_response(&String::from_utf8_lossy(&response.body)) {
            None => Err(ambiguous("returned malformed XML")),
            Some(xml::UploadResponse::Completed) => Ok(()),
            Some(xml::UploadResponse::Error(error)) => {
                let code = if error.code.is_empty() {
                    "S3 returned an embedded error"
                } else {
                    &error.code
                };
                let separator = if error.message.is_empty() { "" } else { ": " };
                Err((
                    Error::new(
                        ErrorKind::Http,
                        format!(
                            "S3 multipart upload completion for \"{url}\" failed: {code}{separator}{}",
                            error.message
                        ),
                    ),
                    Disposition::Definitive,
                ))
            }
            Some(_) => Err(ambiguous("returned an unrecognized response")),
        }
    }

    /// `S3UploadSession::Finalize`: the object as written, in one PUT or by completing the multipart upload.
    pub(super) fn finish(&mut self, requester: &Requester) -> Result<()> {
        if self.finished && self.failure.is_none() {
            return Ok(());
        }
        if let Some(failure) = &self.failure {
            return Err(failure.clone());
        }
        let result = self.finish_inner(requester);
        match result {
            Ok(()) => {
                self.finished = true;
                Ok(())
            }
            Err((error, disposition)) => Err(self.fail(requester, error, disposition)),
        }
    }

    fn finish_inner(&mut self, requester: &Requester) -> std::result::Result<(), (Error, Disposition)> {
        let buffered = self.buffered.take().map(|(buffer, _)| Bytes::from(buffer));
        if self.etags.is_empty() {
            let response = self.put(requester, Operation::Put, &[], buffered.unwrap_or_default())?;
            if response.status != 200 && response.status != 201 {
                return Err((
                    status_error(&requester.params(), &response, Operation::Put, &self.url),
                    Disposition::Definitive,
                ));
            }
            return Ok(());
        }
        if let Some(buffered) = buffered {
            let number = self.reserve_part().map_err(|error| (error, Disposition::Definitive))?;
            self.upload_part(requester, number, buffered)?;
        }
        self.complete(requester)
    }

    /// `LatchFailure` and the cleanup after it: the error, which every later call gives, with what aborting the
    /// multipart upload said if that failed too.
    fn fail(&mut self, requester: &Requester, error: Error, disposition: Disposition) -> Error {
        let mut error = error;
        if disposition == Disposition::Definitive
            && let Some(abort_error) = self.abort_upload(requester)
        {
            error.message = format!("{}\n\nAdditionally, {}", error.message, abort_error.message);
        }
        if disposition == Disposition::Ambiguous {
            self.upload_id = None;
        }
        self.buffered = None;
        self.failure = Some(error.clone());
        error
    }

    /// `AbortMultipartUpload`: the multipart upload, if one was started, aborted; what went wrong, if anything did.
    fn abort_upload(&mut self, requester: &Requester) -> Option<Error> {
        let upload_id = self.upload_id.take()?;
        match requester.try_send(
            &self.url,
            Operation::AbortMultipart,
            &[("uploadId", &upload_id)],
            &[],
            Bytes::new(),
        ) {
            Ok(Ok(response)) if response.status == 204 => None,
            Ok(Ok(response)) => {
                let status = status_error(&requester.params(), &response, Operation::AbortMultipart, &self.url);
                Some(Error::new(
                    status.kind,
                    format!("Failed to abort S3 multipart upload: {}", status.message),
                ))
            }
            Ok(Err(_)) | Err(_) => Some(io(format!(
                "Failed to abort S3 multipart upload for \"{}\": the cleanup request could not be completed",
                self.url
            ))),
        }
    }

    /// `S3UploadSession::Abort`: a file dropped before it was finished; its multipart upload, if any, aborted.
    pub(super) fn abandon(&mut self, requester: &Requester) {
        if self.finished || self.failure.is_some() {
            return;
        }
        self.buffered = None;
        self.abort_upload(requester);
        self.failure = Some(io("Cannot write to an aborted S3 upload".into()));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part_sizes_are_cpp_s() {
        // AWS: parts of 5 MiB doubling over tiers of 910, enough for 80GB in 10000 parts
        let config = Config::new(
            DEFAULT_MAX_FILESIZE,
            DEFAULT_MAX_PARTS_PER_FILE,
            Policy::for_provider(false),
        )
        .unwrap();
        assert_eq!(config.growth_interval, 910);
        assert_eq!(config.target_part_size(0), 5 * MIB);
        assert_eq!(config.target_part_size(909), 5 * MIB);
        assert_eq!(config.target_part_size(910), 10 * MIB);
        assert_eq!(config.direct_part_size(0, 7 * GIB), 5 * GIB);
        // ten parts are ten tiers of one, doubling each part: 5 MiB is enough for 1GB
        let config = Config::new(1_000_000_000, 10, Policy::for_provider(false)).unwrap();
        assert_eq!(config.growth_interval, 1);
        assert_eq!(
            (config.target_part_size(0), config.target_part_size(3)),
            (5 * MIB, 40 * MIB)
        );
        // one part must hold the whole file, a block multiple
        let config = Config::new(100_000_000, 1, Policy::for_provider(false)).unwrap();
        assert_eq!(
            config.initial_part_size,
            100_000_000u64.div_ceil(BLOCK_SIZE) * BLOCK_SIZE
        );
        // R2: fixed parts, of 8 MiB or what the largest file needs
        let config = Config::new(
            DEFAULT_MAX_FILESIZE,
            DEFAULT_MAX_PARTS_PER_FILE,
            Policy::for_provider(true),
        )
        .unwrap();
        assert_eq!(config.target_part_size(0), 8 * MIB);
        assert_eq!(config.target_part_size(5000), 8 * MIB);
        let error = |size, parts| {
            Config::new(size, parts, Policy::for_provider(false))
                .unwrap_err()
                .message
        };
        assert_eq!(error(0, 10), "s3_uploader_max_filesize must be greater than zero");
        assert_eq!(
            error(10, 0),
            "s3_uploader_max_parts_per_file must be between 1 and 10000"
        );
        assert_eq!(
            error(100 * GIB, 1),
            "s3_uploader_max_filesize exceeds the size supported by s3_uploader_max_parts_per_file"
        );
        assert_eq!(
            Config::new(6 * 1024 * GIB, 10_000, Policy::for_provider(true))
                .unwrap_err()
                .message,
            "s3_uploader_max_filesize exceeds the provider's maximum object size"
        );
    }
}
