//! Read-only browsing of the Linux local filesystem.
//!
//! All calls block; do not call them on a UI thread.

use std::ffi::OsStr;
use std::fs::File;
use std::os::unix::ffi::OsStrExt;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use rustix::fd::{AsFd, BorrowedFd, OwnedFd};
use rustix::fs::{
    AtFlags, CWD, Dir, FileType, Mode, OFlags, RenameFlags, Stat, fstat, openat, renameat_with,
    statat, unlinkat,
};
use rustix::io::Errno;

use crate::{EntryKind, Error, Metadata};

/// An open directory handle.
///
/// The handle, not a path, defines what is browsed: renaming or replacing the
/// path after opening does not redirect it. The handle follows the directory
/// object even if another process moves it elsewhere. There is deliberately no
/// way to navigate to a parent. Mount points below the directory are crossed.
#[derive(Debug)]
pub struct Directory {
    fd: OwnedFd,
}

pub type Entry = crate::Entry<Native>;

/// Linux-specific metadata.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Native {
    /// Permission and set-id/sticky bits (`st_mode & 0o7777`).
    pub mode: u32,
    pub uid: u32,
    pub gid: u32,
    /// `device` and `inode` identify an object only while it exists; inodes are reused.
    pub device: u64,
    pub inode: u64,
    pub links: u64,
}

impl Directory {
    /// Opens the directory the user selected as the browsing scope.
    ///
    /// A symbolic link as the final component is refused. Links in earlier
    /// components are resolved by the kernel, since the whole path is the
    /// user's choice of scope.
    pub fn open(path: impl AsRef<Path>) -> Result<Self, Error> {
        // Rebuilding from components drops trailing "/" and "/.", which would
        // otherwise make the kernel follow a final symlink despite NOFOLLOW.
        let path: PathBuf = path.as_ref().components().collect();
        Self::open_at(CWD, path.as_os_str())
    }

    /// Opens an immediate child directory without following symbolic links.
    pub fn open_child(&self, name: &OsStr) -> Result<Self, Error> {
        check_child_name(name)?;
        Self::open_at(self.fd.as_fd(), name)
    }

    /// Opens an immediate child regular file for reading, without following
    /// symbolic links.
    ///
    /// The type is checked on the opened descriptor, so a swap after opening
    /// cannot change what is read. `NONBLOCK` and `NOCTTY` keep a pipe or
    /// terminal from blocking or attaching here; both are ignored for regular files.
    pub fn open_file(&self, name: &OsStr) -> Result<File, Error> {
        check_child_name(name)?;
        let flags =
            OFlags::RDONLY | OFlags::NOFOLLOW | OFlags::NONBLOCK | OFlags::NOCTTY | OFlags::CLOEXEC;
        let fd = match openat(self.fd.as_fd(), name, flags, Mode::empty()) {
            Ok(fd) => fd,
            // `ELOOP` is how Linux refuses a final symbolic link under NOFOLLOW.
            Err(Errno::LOOP) => return Err(Error::Link),
            Err(e) => return Err(io_error(e)),
        };
        match fstat(&fd) {
            Ok(stat) if file_type(&stat) == FileType::RegularFile => Ok(File::from(fd)),
            Ok(_) => Err(Error::NotAFile),
            Err(e) => Err(io_error(e)),
        }
    }

    /// Creates a new empty child file for writing. Fails with `Error::Exists` if the
    /// name is taken, so an existing file or link is never opened or truncated.
    pub fn create_file(&self, name: &OsStr) -> Result<File, Error> {
        check_child_name(name)?;
        let flags =
            OFlags::WRONLY | OFlags::CREATE | OFlags::EXCL | OFlags::NOFOLLOW | OFlags::CLOEXEC;
        // The usual default; the process umask removes bits from it.
        let mode = Mode::from_raw_mode(0o666);
        openat(self.fd.as_fd(), name, flags, mode)
            .map(File::from)
            .map_err(io_error)
    }

    /// Renames a child to a new name in this directory, failing with
    /// `Error::Exists` instead of replacing anything. Fails with an unsupported
    /// error on a filesystem that cannot refuse to replace.
    pub fn rename_no_replace(&self, from: &OsStr, to: &OsStr) -> Result<(), Error> {
        check_child_name(from)?;
        check_child_name(to)?;
        let fd = self.fd.as_fd();
        renameat_with(fd, from, fd, to, RenameFlags::NOREPLACE).map_err(|e| match e {
            // `EINVAL` is how a filesystem without `RENAME_NOREPLACE` answers.
            Errno::INVAL => Error::Io(std::io::ErrorKind::Unsupported.into()),
            e => io_error(e),
        })
    }

    /// Deletes a child that is not a directory. Meant for removing a file this
    /// program created itself, such as a temporary; a link is removed, not followed.
    pub fn remove_file(&self, name: &OsStr) -> Result<(), Error> {
        check_child_name(name)?;
        unlinkat(self.fd.as_fd(), name, AtFlags::empty()).map_err(|e| match e {
            Errno::ISDIR => Error::NotAFile,
            e => io_error(e),
        })
    }
    fn open_at(parent: BorrowedFd<'_>, name: &OsStr) -> Result<Self, Error> {
        let flags = OFlags::RDONLY | OFlags::DIRECTORY | OFlags::NOFOLLOW | OFlags::CLOEXEC;
        match openat(parent, name, flags, Mode::empty()) {
            Ok(fd) => Ok(Self { fd }),
            // Linux reports a refused link as ENOTDIR; this second look only
            // chooses the error category and grants no access.
            Err(e @ (Errno::NOTDIR | Errno::LOOP)) => {
                match statat(parent, name, AtFlags::SYMLINK_NOFOLLOW) {
                    Ok(stat) if kind_of(file_type(&stat)) == EntryKind::Link => Err(Error::Link),
                    _ => Err(io_error(e)),
                }
            }
            Err(e) => Err(io_error(e)),
        }
    }

    /// Lists immediate children, lazily and in filesystem order. Drop the
    /// iterator to cancel.
    ///
    /// An `Err` item means the listing is incomplete; no further items follow.
    /// If the directory has been removed by the time the listing ends, the last
    /// item is `Err(Error::NotFound)`.
    pub fn entries(&self) -> Result<Entries<'_>, Error> {
        let stream = Dir::read_from(&self.fd).map_err(io_error)?;
        Ok(Entries {
            directory: self,
            stream,
            done: false,
        })
    }
}

pub struct Entries<'a> {
    directory: &'a Directory,
    stream: Dir,
    done: bool,
}

impl Iterator for Entries<'_> {
    type Item = Result<Entry, Error>;

    fn next(&mut self) -> Option<Self::Item> {
        if self.done {
            return None;
        }
        loop {
            let raw = match self.stream.next() {
                Some(Ok(raw)) => raw,
                Some(Err(e)) => {
                    self.done = true;
                    return Some(Err(io_error(e)));
                }
                // `rustix` ends the stream normally for a removed directory,
                // so a zero link count is what distinguishes it.
                None => {
                    self.done = true;
                    return match fstat(&self.directory.fd) {
                        Ok(stat) if stat.st_nlink == 0 => Some(Err(Error::NotFound)),
                        Ok(_) => None,
                        Err(e) => Some(Err(io_error(e))),
                    };
                }
            };
            let name = raw.file_name();
            if matches!(name.to_bytes(), b"." | b"..") {
                continue;
            }
            let (kind, metadata) = match statat(&self.directory.fd, name, AtFlags::SYMLINK_NOFOLLOW)
            {
                Ok(stat) => (kind_of(file_type(&stat)), Ok(metadata_of(&stat))),
                Err(e) => (kind_of(raw.file_type()), Err(io_error(e))),
            };
            return Some(Ok(Entry {
                name: OsStr::from_bytes(name.to_bytes()).to_os_string(),
                kind,
                metadata,
            }));
        }
    }
}

fn check_child_name(name: &OsStr) -> Result<(), Error> {
    let bytes = name.as_bytes();
    if matches!(bytes, b"" | b"." | b"..") || bytes.contains(&b'/') || bytes.contains(&0) {
        return Err(Error::InvalidName);
    }
    Ok(())
}

fn io_error(e: Errno) -> Error {
    std::io::Error::from(e).into()
}

fn file_type(stat: &Stat) -> FileType {
    FileType::from_raw_mode(stat.st_mode)
}

fn kind_of(file_type: FileType) -> EntryKind {
    match file_type {
        FileType::RegularFile => EntryKind::File,
        FileType::Directory => EntryKind::Directory,
        FileType::Symlink => EntryKind::Link,
        FileType::Fifo => EntryKind::Fifo,
        FileType::Socket => EntryKind::Socket,
        FileType::BlockDevice => EntryKind::BlockDevice,
        FileType::CharacterDevice => EntryKind::CharDevice,
        _ => EntryKind::Unknown,
    }
}

// `Stat` field types differ between architectures, hence the casts.
#[allow(clippy::unnecessary_cast)]
fn metadata_of(stat: &Stat) -> Metadata<Native> {
    Metadata {
        size: Some(stat.st_size as u64),
        modified: system_time(stat.st_mtime as i64, stat.st_mtime_nsec as u32),
        native: Native {
            mode: stat.st_mode as u32 & 0o7777,
            uid: stat.st_uid,
            gid: stat.st_gid,
            device: stat.st_dev as u64,
            inode: stat.st_ino as u64,
            links: stat.st_nlink as u64,
        },
    }
}

/// `None` if the timestamp cannot be represented.
fn system_time(seconds: i64, nanos: u32) -> Option<SystemTime> {
    let whole = Duration::from_secs(seconds.unsigned_abs());
    let base = if seconds < 0 {
        UNIX_EPOCH.checked_sub(whole)
    } else {
        UNIX_EPOCH.checked_add(whole)
    };
    base?.checked_add(Duration::from_nanos(nanos.into()))
}
