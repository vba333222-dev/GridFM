//! GRID filesystem access: shared entry types and local provider adapters.

use std::{fmt, io};

#[cfg(target_os = "linux")]
pub mod linux;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EntryKind {
    File,
    Directory,
    Symlink,
    Fifo,
    Socket,
    BlockDevice,
    CharDevice,
    Unknown,
}

/// Error categories. Deliberately carries no paths or names, so it is safe to log.
#[derive(Debug)]
#[non_exhaustive]
pub enum Error {
    /// A child name that is not a single path component.
    InvalidName,
    NotFound,
    PermissionDenied,
    NotADirectory,
    /// The target is a symbolic link, which is never followed implicitly.
    Symlink,
    Io(io::Error),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::InvalidName => f.write_str("invalid entry name"),
            Error::NotFound => f.write_str("not found"),
            Error::PermissionDenied => f.write_str("permission denied"),
            Error::NotADirectory => f.write_str("not a directory"),
            Error::Symlink => f.write_str("symbolic link not followed"),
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
            io::ErrorKind::PermissionDenied => Error::PermissionDenied,
            io::ErrorKind::NotADirectory => Error::NotADirectory,
            _ => Error::Io(e),
        }
    }
}
