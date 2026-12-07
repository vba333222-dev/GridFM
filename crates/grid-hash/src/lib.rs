//! Streaming SHA-256 with bounded memory, cancellation, and a structured result.
//!
//! SHA-256 here is a content fingerprint for comparison and integrity diagnostics.
//! It is not authentication, and equal digests do not prove two paths are one object.
//!
//! The hasher reads from any [`Read`], so it is independent of the filesystem
//! provider. Detecting that a file changed while it was read is the caller's job:
//! compare the metadata or identity from before and after the call.

use std::io::{self, ErrorKind, Read};
use std::sync::atomic::{AtomicBool, Ordering};

/// Size of the one buffer used per hash, whatever the input size.
const BUFFER_BYTES: usize = 64 * 1024;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Algorithm {
    Sha256,
}

/// Incremental SHA-256 for callers that already read the data themselves, such as a
/// copy that hashes bytes as it writes them.
pub struct Hasher(sha2::Sha256);

impl Hasher {
    pub fn new() -> Self {
        use sha2::Digest;
        Self(sha2::Sha256::new())
    }

    pub fn update(&mut self, data: &[u8]) {
        use sha2::Digest;
        self.0.update(data);
    }

    pub fn finalize(self) -> [u8; 32] {
        use sha2::Digest;
        self.0.finalize().into()
    }
}

impl Default for Hasher {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Debug)]
pub enum Status {
    /// The whole input was read.
    Completed { digest: [u8; 32] },
    /// `cancel` was set. No digest exists for partial input.
    Cancelled,
    /// A read failed. No digest exists for partial input.
    Failed(io::Error),
}

#[derive(Debug)]
pub struct Report {
    pub algorithm: Algorithm,
    /// Bytes read before the hash completed, was cancelled, or failed.
    pub size: u64,
    pub status: Status,
}

/// Hashes `reader` to its end.
///
/// `cancel` is checked before every read, so cancellation takes effect within one
/// buffer. `progress` receives the running byte count after every read.
pub fn sha256(mut reader: impl Read, cancel: &AtomicBool, mut progress: impl FnMut(u64)) -> Report {
    let mut hasher = Hasher::new();
    let mut buffer = vec![0u8; BUFFER_BYTES];
    let mut size = 0u64;
    let status = loop {
        if cancel.load(Ordering::Relaxed) {
            break Status::Cancelled;
        }
        match reader.read(&mut buffer) {
            Ok(0) => {
                break Status::Completed {
                    digest: hasher.finalize(),
                };
            }
            Ok(n) => {
                hasher.update(&buffer[..n]);
                size += n as u64;
                progress(size);
            }
            Err(e) if e.kind() == ErrorKind::Interrupted => {}
            Err(e) => break Status::Failed(e),
        }
    };
    Report {
        algorithm: Algorithm::Sha256,
        size,
        status,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    fn run(data: &[u8]) -> Report {
        sha256(Cursor::new(data), &AtomicBool::new(false), |_| {})
    }

    fn hex(report: &Report) -> String {
        match &report.status {
            Status::Completed { digest } => digest.iter().map(|b| format!("{b:02x}")).collect(),
            other => panic!("not completed: {other:?}"),
        }
    }

    const ABC: &str = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";

    #[test]
    fn matches_known_vectors() {
        let empty = run(b"");
        assert_eq!(
            hex(&empty),
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
        );
        assert_eq!(empty.size, 0);
        let abc = run(b"abc");
        assert_eq!(hex(&abc), ABC);
        assert_eq!(abc.size, 3);
    }

    /// Spans many buffers, and a size that is not a multiple of the buffer.
    #[test]
    fn matches_the_million_a_vector_across_buffers() {
        let report = run(&vec![b'a'; 1_000_000]);
        assert_eq!(
            hex(&report),
            "cdc76e5c9914fb9281a1c7e284d73e67f1809a48a497200e046d39ccc7112cd0"
        );
        assert_eq!(report.size, 1_000_000);
    }

    /// Memory stays bounded: 64 MiB is streamed from a reader that holds no data.
    #[test]
    fn streams_input_larger_than_any_buffer() {
        let total = 64 * 1024 * 1024u64;
        let report = sha256(io::repeat(0).take(total), &AtomicBool::new(false), |_| {});
        assert!(matches!(report.status, Status::Completed { .. }));
        assert_eq!(report.size, total);
    }

    #[test]
    fn cancellation_stops_without_a_digest() {
        let cancel = AtomicBool::new(false);
        let limit = 3 * BUFFER_BYTES as u64;
        let report = sha256(io::repeat(0), &cancel, |size| {
            if size >= limit {
                cancel.store(true, Ordering::Relaxed);
            }
        });
        assert!(matches!(report.status, Status::Cancelled));
        assert_eq!(report.size, limit);
    }

    #[test]
    fn already_cancelled_reads_nothing() {
        let report = sha256(Cursor::new(b"abc"), &AtomicBool::new(true), |_| {});
        assert!(matches!(report.status, Status::Cancelled));
        assert_eq!(report.size, 0);
    }

    struct FailsAfter(usize);

    impl Read for FailsAfter {
        fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
            if self.0 == 0 {
                return Err(io::Error::from(ErrorKind::PermissionDenied));
            }
            let n = self.0.min(buf.len());
            buf[..n].fill(7);
            self.0 -= n;
            Ok(n)
        }
    }

    #[test]
    fn read_error_is_reported_with_bytes_read_so_far() {
        let report = sha256(FailsAfter(10), &AtomicBool::new(false), |_| {});
        assert_eq!(report.size, 10);
        match report.status {
            Status::Failed(e) => assert_eq!(e.kind(), ErrorKind::PermissionDenied),
            other => panic!("expected failure: {other:?}"),
        }
    }

    /// Interrupted, then "abc", then end of input.
    struct InterruptedFirst(u8);

    impl Read for InterruptedFirst {
        fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
            self.0 += 1;
            match self.0 {
                1 => Err(io::Error::from(ErrorKind::Interrupted)),
                2 => {
                    buf[..3].copy_from_slice(b"abc");
                    Ok(3)
                }
                _ => Ok(0),
            }
        }
    }

    #[test]
    fn interrupted_reads_are_retried() {
        let report = sha256(InterruptedFirst(0), &AtomicBool::new(false), |_| {});
        assert_eq!(hex(&report), ABC);
    }
}
