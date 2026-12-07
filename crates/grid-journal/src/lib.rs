//! Local SQLite storage and the operation journal.
//!
//! The journal records what GRID itself did (type, time, status, byte counts, error
//! categories) so the user can review it and so work interrupted by a crash can be
//! found again. It never stores file contents, and it never touches the files itself:
//! cleanup after a crash is the caller's decision.
//!
//! All calls block; do not call them on a UI thread.

mod db;
mod journal;

use std::fmt;

pub use journal::{
    Initiator, Interrupted, InterruptedItem, ItemId, ItemStatus, Journal, OperationId,
    OperationType, Status,
};

/// Deliberately carries no paths, names or SQL parameters, so it is safe to log.
#[derive(Debug)]
#[non_exhaustive]
pub enum Error {
    Database(rusqlite::Error),
    /// The database was written by a newer version of GRID. It is left untouched.
    SchemaNewer,
    /// An applied migration no longer matches the one shipped with this build.
    MigrationChanged {
        version: u32,
    },
    /// The filesystem refused write-ahead logging; the database is not used.
    WriteAheadLogUnavailable,
    /// The operation or item is not in a state that allows this change.
    InvalidState,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Database(e) => write!(f, "database error: {e}"),
            Error::SchemaNewer => f.write_str("database was created by a newer version"),
            Error::MigrationChanged { version } => {
                write!(f, "migration {version} does not match the applied one")
            }
            Error::WriteAheadLogUnavailable => {
                f.write_str("write-ahead logging is unavailable here")
            }
            Error::InvalidState => f.write_str("operation is not in a valid state"),
        }
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Error::Database(e) => Some(e),
            _ => None,
        }
    }
}

impl From<rusqlite::Error> for Error {
    fn from(e: rusqlite::Error) -> Self {
        Error::Database(e)
    }
}
