//! GRID filesystem access: shared entry types and local provider adapters.

use std::ffi::OsString;
use std::time::SystemTime;
use std::{fmt, io};

#[cfg(any(windows, target_os = "linux"))]
pub mod copy;
#[cfg(target_os = "linux")]
pub mod linux;
#[cfg(any(windows, test))]
mod win32;
#[cfg(windows)]
pub mod windows;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EntryKind {
    File,
    Directory,
    /// Redirects elsewhere (symbolic link, junction); never followed implicitly.
    Link,
    Fifo,
    Socket,
    BlockDevice,
    CharDevice,
    Unknown,
}

/// A snapshot of one child. It may be stale as soon as it is returned.
#[derive(Debug)]
pub struct Entry<N> {
    /// Native name, lossless; not necessarily valid Unicode.
    pub name: OsString,
    pub kind: EntryKind,
    /// `Err` if the entry vanished or could not be inspected after being listed.
    pub metadata: Result<Metadata<N>, Error>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Metadata<N> {
    /// `None` means unknown, not zero. For a link, this is not the target's size.
    pub size: Option<u64>,
    pub modified: Option<SystemTime>,
    /// Provider-specific details.
    pub native: N,
}

/// Error categories. Deliberately carries no paths or names, so it is safe to log.
#[derive(Debug)]
#[non_exhaustive]
pub enum Error {
    /// A child name that is not a single path component.
    InvalidName,
    NotFound,
    /// The name already exists; nothing was replaced.
    Exists,
    /// A copy source changed while it was being read.
    SourceChanged,
    /// A copy did not read back identical to its source.
    VerifyFailed,
    PermissionDenied,
    NotADirectory,
    /// Not a regular file (a directory, device, pipe, or socket).
    NotAFile,
    /// The target is a link, which is never followed implicitly.
    Link,
    /// In use by another process.
    Locked,
    /// The device or network location cannot be reached.
    Unavailable,
    Io(io::Error),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::InvalidName => f.write_str("invalid entry name"),
            Error::NotFound => f.write_str("not found"),
            Error::Exists => f.write_str("already exists"),
            Error::SourceChanged => f.write_str("source changed during copy"),
            Error::VerifyFailed => f.write_str("copy did not verify"),
            Error::PermissionDenied => f.write_str("permission denied"),
            Error::NotADirectory => f.write_str("not a directory"),
            Error::NotAFile => f.write_str("not a regular file"),
            Error::Link => f.write_str("link not followed"),
            Error::Locked => f.write_str("in use by another process"),
            Error::Unavailable => f.write_str("location unavailable"),
            Error::Io(e) => write!(f, "I/O error: {e}"),
        }
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Error::Io(e) => Some(e),
            _ => None,
        }
    }
}

impl From<io::Error> for Error {
    fn from(e: io::Error) -> Self {
        match e.kind() {
            io::ErrorKind::NotFound => Error::NotFound,
            io::ErrorKind::AlreadyExists => Error::Exists,
            io::ErrorKind::PermissionDenied => Error::PermissionDenied,
            io::ErrorKind::NotADirectory => Error::NotADirectory,
            _ => Error::Io(e),
        }
    }
}
