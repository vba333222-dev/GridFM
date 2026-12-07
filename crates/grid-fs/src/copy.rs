//! Copy of one regular file into a directory, without ever replacing anything.
//!
//! The data goes to a temporary file in the destination directory. Only a complete,
//! checked copy is renamed to the destination name, and that rename fails rather than
//! replace an existing entry, so the name never holds a half-written file. See
//! `docs/development/Milestone-004-Copy-Design.md`.
//!
//! All calls block; do not call them on a UI thread.

use std::ffi::{OsStr, OsString};
use std::io::{self, ErrorKind, Read, Write};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::time::SystemTime;

use grid_hash::Hasher;

use crate::Error;
#[cfg(target_os = "linux")]
use crate::linux::Directory;
#[cfg(windows)]
use crate::windows::Directory;

/// One buffer per copy, whatever the file size.
const BUFFER_BYTES: usize = 64 * 1024;
/// Tries to find an unused temporary name before giving up.
const TEMPORARY_ATTEMPTS: u32 = 8;

#[derive(Debug, Clone, Copy)]
pub struct Options {
    /// Read the finished copy back and compare it with the source before publishing.
    /// Costs one extra read of the file.
    pub verify: bool,
}

impl Default for Options {
    fn default() -> Self {
        Self { verify: true }
    }
}

#[derive(Debug)]
pub enum Status {
    /// The destination name now holds the complete copy.
    Completed { digest: [u8; 32] },
    /// `cancel` was set. The destination name was not created.
    Cancelled,
    /// The destination name was not created.
    Failed(Error),
}

/// What happened. Holds no names or contents, so it is safe to log and journal.
#[derive(Debug)]
pub struct Report {
    /// Bytes written to the temporary file.
    pub bytes: u64,
    pub status: Status,
    /// True only if the copy was read back and matched the source.
    pub verified: bool,
    /// False means a `.grid-copy-*.part` file may remain in the destination directory.
    pub temporary_removed: bool,
}

enum Stop {
    Cancelled,
    Failed(Error),
}

impl From<Error> for Stop {
    fn from(e: Error) -> Self {
        Stop::Failed(e)
    }
}

impl From<io::Error> for Stop {
    fn from(e: io::Error) -> Self {
        Stop::Failed(e.into())
    }
}

/// Copies `source` in `source_dir` to `dest` in `dest_dir`.
///
/// Content and modified time are copied; permissions, ACLs, extended attributes,
/// alternate data streams and hard links are not. `cancel` is checked before every
/// read, and `progress` receives the bytes written so far after every write.
pub fn copy_file(
    source_dir: &Directory,
    source: &OsStr,
    dest_dir: &Directory,
    dest: &OsStr,
    options: &Options,
    cancel: &AtomicBool,
    progress: impl FnMut(u64),
) -> Report {
    let mut run = Run {
        bytes: 0,
        verified: false,
        temporary: None,
    };
    let result = run.copy(
        source_dir, source, dest_dir, dest, options, cancel, progress,
    );
    // Every handle `copy` opened is closed by now, so the temporary can be removed.
    let temporary_removed = match run.temporary.take() {
        None => true,
        Some(name) => dest_dir.remove_file(&name).is_ok(),
    };
    Report {
        bytes: run.bytes,
        status: match result {
            Ok(digest) => Status::Completed { digest },
            Err(Stop::Cancelled) => Status::Cancelled,
            Err(Stop::Failed(e)) => Status::Failed(e),
        },
        verified: run.verified,
        temporary_removed,
    }
}

struct Run {
    bytes: u64,
    verified: bool,
    /// Set while a temporary file we created may exist.
    temporary: Option<OsString>,
}

/// What must be unchanged between the first and last look at the source.
#[derive(PartialEq)]
struct Snapshot {
    length: u64,
    modified: Option<SystemTime>,
}

impl Run {
    #[allow(clippy::too_many_arguments)]
    fn copy(
        &mut self,
        source_dir: &Directory,
        source: &OsStr,
        dest_dir: &Directory,
        dest: &OsStr,
        options: &Options,
        cancel: &AtomicBool,
        mut progress: impl FnMut(u64),
    ) -> Result<[u8; 32], Stop> {
        // A fast, early answer. The no-replace rename at the end is what actually
        // guarantees nothing is overwritten.
        match dest_dir.open_file(dest) {
            Ok(_) | Err(Error::Link | Error::NotAFile) => return Err(Error::Exists.into()),
            Err(Error::InvalidName) => return Err(Error::InvalidName.into()),
            Err(_) => {}
        }

        let mut input = source_dir.open_file(source)?;
        let before = snapshot(&input)?;
        let (name, mut output) = create_temporary(dest_dir)?;
        self.temporary = Some(name.clone());

        let mut hasher = Hasher::new();
        let mut buffer = vec![0u8; BUFFER_BYTES];
        loop {
            if cancel.load(Ordering::Relaxed) {
                return Err(Stop::Cancelled);
            }
            let read = match input.read(&mut buffer) {
                Ok(0) => break,
                Ok(n) => n,
                Err(e) if e.kind() == ErrorKind::Interrupted => continue,
                Err(e) => return Err(e.into()),
            };
            hasher.update(&buffer[..read]);
            output.write_all(&buffer[..read])?;
            self.bytes += read as u64;
            progress(self.bytes);
        }

        let after = snapshot(&input)?;
        if after != before || self.bytes != before.length {
            return Err(Error::SourceChanged.into());
        }
        output.sync_all()?;
        if let Some(modified) = before.modified {
            output.set_modified(modified)?;
        }
        drop(output);
        let digest = hasher.finalize();

        if options.verify {
            let copy = dest_dir.open_file(&name)?;
            let read_back = grid_hash::sha256(copy, cancel, |_| {});
            match read_back.status {
                grid_hash::Status::Completed { digest: d } if d == digest => {
                    self.verified = true;
                }
                grid_hash::Status::Completed { .. } => return Err(Error::VerifyFailed.into()),
                grid_hash::Status::Cancelled => return Err(Stop::Cancelled),
                grid_hash::Status::Failed(e) => return Err(e.into()),
            }
        }
        if cancel.load(Ordering::Relaxed) {
            return Err(Stop::Cancelled);
        }

        dest_dir.rename_no_replace(&name, dest)?;
        self.temporary = None;
        Ok(digest)
    }
}

fn snapshot(file: &std::fs::File) -> Result<Snapshot, Error> {
    let metadata = file.metadata()?;
    Ok(Snapshot {
        length: metadata.len(),
        modified: metadata.modified().ok(),
    })
}

/// Creates an unused `.grid-copy-*.part` file. The name only has to be unique
/// enough that creating it fails, rather than succeeds wrongly, on a collision.
fn create_temporary(directory: &Directory) -> Result<(OsString, std::fs::File), Error> {
    static NEXT: AtomicU32 = AtomicU32::new(0);
    for _ in 0..TEMPORARY_ATTEMPTS {
        let nanos = SystemTime::now()
            .duration_since(SystemTime::UNIX_EPOCH)
            .map_or(0, |d| d.subsec_nanos());
        let name = OsString::from(format!(
            ".grid-copy-{}-{}-{nanos}.part",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        match directory.create_file(&name) {
            Ok(file) => return Ok((name, file)),
            Err(Error::Exists) => {}
            Err(e) => return Err(e),
        }
    }
    Err(Error::Exists)
}

/// Names of `.grid-copy-*.part` files in `directory`: what an interrupted copy leaves
/// behind. Only lists; deleting is the caller's decision, through
/// `Directory::remove_file`. A name alone does not prove the copy is dead, so check
/// that no copy is running in this directory first.
pub fn find_temporaries(directory: &Directory) -> Result<Vec<OsString>, Error> {
    let mut found = Vec::new();
    for entry in directory.entries()? {
        let entry = entry?;
        let is_temporary = entry
            .name
            .to_str()
            .is_some_and(|n| n.starts_with(".grid-copy-") && n.ends_with(".part"));
        if is_temporary && entry.kind == crate::EntryKind::File {
            found.push(entry.name);
        }
    }
    found.sort();
    Ok(found)
}
