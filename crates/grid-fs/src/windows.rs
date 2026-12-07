//! Read-only browsing of local Windows filesystems.
//!
//! All calls block; do not call them on a UI thread. All `unsafe` of this
//! provider lives here; record parsing and policy are in `win32.rs`.

use std::ffi::{OsStr, OsString, c_void};
use std::fs::{File, OpenOptions};
use std::io;
use std::mem::{offset_of, size_of, size_of_val, zeroed};
use std::os::windows::ffi::{OsStrExt, OsStringExt};
use std::os::windows::fs::OpenOptionsExt;
use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle};
use std::path::{Path, PathBuf};
use std::ptr::{null, null_mut};
use std::time::SystemTime;

use windows_sys::Wdk::Foundation::OBJECT_ATTRIBUTES;
use windows_sys::Wdk::Storage::FileSystem::{
    FILE_CREATE, FILE_DIRECTORY_FILE, FILE_NON_DIRECTORY_FILE, FILE_OPEN,
    FILE_OPEN_FOR_BACKUP_INTENT, FILE_OPEN_REPARSE_POINT, FILE_RENAME_INFORMATION,
    FILE_SYNCHRONOUS_IO_NONALERT, FileRenameInformationEx, NtCreateFile, NtSetInformationFile,
};
use windows_sys::Win32::Foundation::{
    ERROR_FILE_NOT_FOUND, ERROR_NO_MORE_FILES, OBJ_CASE_INSENSITIVE, RtlNtStatusToDosError,
    STATUS_DELETE_PENDING, UNICODE_STRING,
};
use windows_sys::Win32::Storage::FileSystem::{
    DELETE, FILE_ATTRIBUTE_DIRECTORY, FILE_ATTRIBUTE_REPARSE_POINT, FILE_ATTRIBUTE_TAG_INFO,
    FILE_DISPOSITION_FLAG_DELETE, FILE_DISPOSITION_INFO_EX, FILE_FLAG_BACKUP_SEMANTICS,
    FILE_FLAG_OPEN_REPARSE_POINT, FILE_ID_EXTD_DIR_INFO, FILE_ID_INFO, FILE_INFO_BY_HANDLE_CLASS,
    FILE_LIST_DIRECTORY, FILE_READ_ATTRIBUTES, FILE_READ_DATA, FILE_SHARE_DELETE, FILE_SHARE_READ,
    FILE_SHARE_WRITE, FILE_STANDARD_INFO, FILE_WRITE_ATTRIBUTES, FILE_WRITE_DATA,
    FileAttributeTagInfo, FileDispositionInfoEx, FileIdExtdDirectoryInfo,
    FileIdExtdDirectoryRestartInfo, FileIdInfo, FileStandardInfo, GetFileInformationByHandleEx,
    SYNCHRONIZE, SetFileInformationByHandle,
};
use windows_sys::Win32::System::IO::IO_STATUS_BLOCK;
use windows_sys::Win32::System::SystemServices::{IO_REPARSE_TAG_CLOUD, IO_REPARSE_TAG_CLOUD_MASK};

pub use crate::win32::Identity;
use crate::win32::{self, Record, Reparse, classify, error_from_code};
use crate::{EntryKind, Error, Metadata};

// The portable parser hardcodes these; fail the build if the SDK disagrees.
const _: () = {
    assert!(offset_of!(FILE_ID_EXTD_DIR_INFO, CreationTime) == 8);
    assert!(offset_of!(FILE_ID_EXTD_DIR_INFO, LastWriteTime) == 24);
    assert!(offset_of!(FILE_ID_EXTD_DIR_INFO, EndOfFile) == 40);
    assert!(offset_of!(FILE_ID_EXTD_DIR_INFO, FileAttributes) == 56);
    assert!(offset_of!(FILE_ID_EXTD_DIR_INFO, FileNameLength) == 60);
    assert!(offset_of!(FILE_ID_EXTD_DIR_INFO, ReparsePointTag) == 68);
    assert!(offset_of!(FILE_ID_EXTD_DIR_INFO, FileId) == 72);
    assert!(offset_of!(FILE_ID_EXTD_DIR_INFO, FileName) == win32::RECORD_NAME_OFFSET);
    assert!(win32::ATTRIBUTE_DIRECTORY == FILE_ATTRIBUTE_DIRECTORY);
    assert!(win32::ATTRIBUTE_REPARSE_POINT == FILE_ATTRIBUTE_REPARSE_POINT);
    assert!(win32::CLOUD_TAG == IO_REPARSE_TAG_CLOUD);
    assert!(win32::CLOUD_TAG_VARIANT_MASK == IO_REPARSE_TAG_CLOUD_MASK);
};

const ACCESS: u32 = FILE_LIST_DIRECTORY | FILE_READ_ATTRIBUTES | SYNCHRONIZE;
// Sharing delete lets other programs rename or remove what is being browsed.
const SHARE: u32 = FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE;
/// 64 KiB, as `u64` for the alignment the API requires.
const BUFFER_WORDS: usize = 8 * 1024;

pub type Entry = crate::Entry<Native>;

/// Windows-specific metadata, as recorded in the directory at listing time.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Native {
    pub attributes: u32,
    /// Only when the reparse attribute is set.
    pub reparse_tag: Option<u32>,
    pub created: Option<SystemTime>,
    /// A hint only: IDs can be reused, and some filesystems provide none.
    pub identity: Option<Identity>,
}

/// An open directory handle.
///
/// The handle, not a path, defines what is browsed. It follows the directory if
/// another process moves it. Links, including volume mount points, are refused.
#[derive(Debug)]
pub struct Directory {
    handle: OwnedHandle,
    identity: Option<Identity>,
    /// Opened through the two-step cloud path; `identity` is then always set.
    cloud: bool,
}

impl Directory {
    /// Opens the directory the user selected as the browsing scope.
    ///
    /// A link as the final component is refused. Links in earlier components are
    /// followed by Windows, since the whole path is the user's choice of scope.
    /// Never pass a path taken from untrusted data: a UNC path contacts a server.
    pub fn open(path: impl AsRef<Path>) -> Result<Self, Error> {
        // Drops trailing separators and "." so that the final link is seen.
        let path: PathBuf = path.as_ref().components().collect();
        let file = OpenOptions::new()
            .access_mode(ACCESS)
            .share_mode(SHARE)
            .custom_flags(FILE_FLAG_BACKUP_SEMANTICS | FILE_FLAG_OPEN_REPARSE_POINT)
            .open(path)
            .map_err(os_error)?;
        Self::admit(file.into())
    }

    /// Opens an immediate child directory without following links.
    pub fn open_child(&self, name: &OsStr) -> Result<Self, Error> {
        let name: Vec<u16> = name.encode_wide().collect();
        if !win32::valid_child_name(&name) {
            return Err(Error::InvalidName);
        }
        match open_relative(
            &self.handle,
            &name,
            ACCESS,
            FILE_OPEN,
            FILE_DIRECTORY_FILE | FILE_OPEN_REPARSE_POINT,
        ) {
            Ok(handle) => Self::admit(handle),
            Err(Error::NotADirectory) => {
                // Only chooses the error category, so a file link reads as a link.
                let probe = open_relative(
                    &self.handle,
                    &name,
                    FILE_READ_ATTRIBUTES | SYNCHRONIZE,
                    FILE_OPEN,
                    FILE_OPEN_REPARSE_POINT,
                )
                .and_then(|handle| tag_of(&handle));
                match probe {
                    Ok((_, Reparse::Surrogate)) => Err(Error::Link),
                    _ => Err(Error::NotADirectory),
                }
            }
            Err(e) => Err(e),
        }
    }

    /// Decides, from the opened object itself, whether it may be browsed.
    fn admit(handle: OwnedHandle) -> Result<Self, Error> {
        let (attributes, reparse) = tag_of(&handle)?;
        if reparse == Reparse::Surrogate {
            return Err(Error::Link);
        }
        if attributes & FILE_ATTRIBUTE_DIRECTORY == 0 {
            return Err(Error::NotADirectory);
        }
        match reparse {
            Reparse::None => Ok(Self {
                // Optional here: some filesystems have no file IDs.
                identity: identity_of(&handle).unwrap_or(None),
                handle,
                cloud: false,
            }),
            Reparse::Cloud => {
                let identity = identity_of(&handle)?.ok_or_else(unverified)?;
                // Reopens the held object, not its name, so nothing swapped in
                // under the name can be followed.
                let reopened = reopen(&handle, true)?;
                verify(&reopened, true, Some(identity))?;
                Ok(Self {
                    handle: reopened,
                    identity: Some(identity),
                    cloud: true,
                })
            }
            Reparse::Surrogate | Reparse::Other => Err(unsupported()),
        }
    }

    /// Opens an immediate child regular file for reading, without following links.
    ///
    /// Refuses links, directories, and any other reparse point. Cloud placeholders
    /// are refused too, since reading one would download it.
    pub fn open_file(&self, name: &OsStr) -> Result<File, Error> {
        let name: Vec<u16> = name.encode_wide().collect();
        if !win32::valid_child_name(&name) {
            return Err(Error::InvalidName);
        }
        let handle = open_relative(
            &self.handle,
            &name,
            FILE_READ_DATA | FILE_READ_ATTRIBUTES | SYNCHRONIZE,
            FILE_OPEN,
            FILE_OPEN_REPARSE_POINT,
        )?;
        let (attributes, reparse) = tag_of(&handle)?;
        match reparse {
            Reparse::None => {}
            Reparse::Surrogate => return Err(Error::Link),
            Reparse::Cloud | Reparse::Other => return Err(unsupported()),
        }
        if attributes & FILE_ATTRIBUTE_DIRECTORY != 0 {
            return Err(Error::NotAFile);
        }
        Ok(File::from(handle))
    }
    /// Creates a new empty child file for writing. Fails with `Error::Exists` if the
    /// name is taken, so an existing file is never opened or truncated.
    pub fn create_file(&self, name: &OsStr) -> Result<File, Error> {
        let name = child_name(name)?;
        let handle = open_relative(
            &self.handle,
            &name,
            FILE_WRITE_DATA | FILE_WRITE_ATTRIBUTES | FILE_READ_ATTRIBUTES | SYNCHRONIZE,
            FILE_CREATE,
            FILE_NON_DIRECTORY_FILE,
        )?;
        Ok(File::from(handle))
    }

    /// Renames a child file to a new name in this directory, failing with
    /// `Error::Exists` instead of replacing anything.
    pub fn rename_no_replace(&self, from: &OsStr, to: &OsStr) -> Result<(), Error> {
        let (from, to) = (child_name(from)?, child_name(to)?);
        let handle = self.open_plain_file(&from, DELETE)?;
        // Room for the header and the name; `u64` units give the alignment the
        // structure needs.
        let name_bytes = to.len() * size_of::<u16>();
        let mut buffer =
            vec![0u64; (offset_of!(FILE_RENAME_INFORMATION, FileName) + name_bytes).div_ceil(8)];
        let info = buffer.as_mut_ptr().cast::<FILE_RENAME_INFORMATION>();
        // SAFETY: `buffer` is zeroed, 8-aligned, and large enough for the header
        // plus `to.len()` UTF-16 units written at `FileName`. No flag is set, so
        // an existing target is not replaced. SetFileInformationByHandle rejects a
        // root directory, hence the native call.
        let status = unsafe {
            (*info).RootDirectory = self.handle.as_raw_handle();
            (*info).FileNameLength = name_bytes as u32;
            std::ptr::copy_nonoverlapping(
                to.as_ptr(),
                std::ptr::addr_of_mut!((*info).FileName).cast::<u16>(),
                to.len(),
            );
            let mut status_block: IO_STATUS_BLOCK = zeroed();
            NtSetInformationFile(
                handle.as_raw_handle(),
                &mut status_block,
                info.cast::<c_void>(),
                size_of_val(buffer.as_slice()) as u32,
                FileRenameInformationEx,
            )
        };
        if status < 0 {
            // SAFETY: a pure status code conversion.
            return Err(error_from_code(unsafe { RtlNtStatusToDosError(status) }));
        }
        Ok(())
    }

    /// Deletes a child regular file. Meant for removing a file this program created
    /// itself, such as a temporary; it refuses directories and every reparse point.
    pub fn remove_file(&self, name: &OsStr) -> Result<(), Error> {
        let name = child_name(name)?;
        let handle = self.open_plain_file(&name, DELETE)?;
        let info = FILE_DISPOSITION_INFO_EX {
            Flags: FILE_DISPOSITION_FLAG_DELETE,
        };
        // SAFETY: `info` is the input type of this class and outlives the call.
        let succeeded = unsafe {
            SetFileInformationByHandle(
                handle.as_raw_handle(),
                FileDispositionInfoEx,
                std::ptr::from_ref(&info).cast::<c_void>(),
                size_of::<FILE_DISPOSITION_INFO_EX>() as u32,
            )
        };
        if succeeded == 0 {
            return Err(os_error(io::Error::last_os_error()));
        }
        Ok(())
    }

    /// Opens an existing child that is neither a directory nor any kind of reparse
    /// point, with `access` in addition to the rights needed to check that.
    fn open_plain_file(&self, name: &[u16], access: u32) -> Result<OwnedHandle, Error> {
        let handle = open_relative(
            &self.handle,
            name,
            access | FILE_READ_ATTRIBUTES | SYNCHRONIZE,
            FILE_OPEN,
            FILE_OPEN_REPARSE_POINT,
        )?;
        let (attributes, reparse) = tag_of(&handle)?;
        match reparse {
            Reparse::None => {}
            Reparse::Surrogate => return Err(Error::Link),
            Reparse::Cloud | Reparse::Other => return Err(unsupported()),
        }
        if attributes & FILE_ATTRIBUTE_DIRECTORY != 0 {
            return Err(Error::NotAFile);
        }
        Ok(handle)
    }
    /// Lists immediate children, lazily and in filesystem order. Drop the
    /// iterator to cancel.
    ///
    /// An `Err` item means the listing is incomplete; no further items follow.
    /// If the directory has been removed by the time the listing ends, the last
    /// item is `Err(Error::NotFound)`.
    pub fn entries(&self) -> Result<Entries, Error> {
        // The enumeration cursor belongs to the handle, so each listing needs its own.
        let handle = reopen(&self.handle, self.cloud)?;
        verify(&handle, self.cloud, self.identity)?;
        Ok(Entries {
            handle,
            volume: self.identity.map(|identity| identity.volume),
            buffer: vec![0; BUFFER_WORDS],
            pending: Vec::new().into_iter(),
            started: false,
            done: false,
        })
    }
}

pub struct Entries {
    handle: OwnedHandle,
    volume: Option<u64>,
    buffer: Vec<u64>,
    pending: std::vec::IntoIter<Record>,
    started: bool,
    done: bool,
}

impl Entries {
    /// `None` at the end of the directory.
    fn read_batch(&mut self) -> Result<Option<Vec<Record>>, Error> {
        let class = if self.started {
            FileIdExtdDirectoryInfo
        } else {
            FileIdExtdDirectoryRestartInfo
        };
        self.buffer.fill(0);
        let length = size_of_val(self.buffer.as_slice());
        // SAFETY: the pointer and length describe `buffer`, borrowed mutably.
        let succeeded = unsafe {
            GetFileInformationByHandleEx(
                self.handle.as_raw_handle(),
                class,
                self.buffer.as_mut_ptr().cast::<c_void>(),
                length as u32,
            )
        };
        if succeeded == 0 {
            let error = io::Error::last_os_error();
            let code = error.raw_os_error().map(|code| code as u32);
            return match code {
                Some(ERROR_NO_MORE_FILES) => Ok(None),
                // An empty volume root has no "." entries to return.
                Some(ERROR_FILE_NOT_FOUND) if !self.started => Ok(None),
                _ => Err(os_error(error)),
            };
        }
        self.started = true;
        // SAFETY: the `u64` buffer is initialized and `length` bytes long.
        let bytes = unsafe { std::slice::from_raw_parts(self.buffer.as_ptr().cast(), length) };
        win32::parse_records(bytes)
            .map(Some)
            .map_err(|_| Error::Io(io::ErrorKind::InvalidData.into()))
    }

    /// A removed directory can end its listing normally.
    fn check_still_present(&self) -> Result<(), Error> {
        // SAFETY: `FILE_STANDARD_INFO` is the output type of this class.
        let info: FILE_STANDARD_INFO = unsafe { query(&self.handle, FileStandardInfo)? };
        if info.DeletePending || info.NumberOfLinks == 0 {
            return Err(Error::NotFound);
        }
        Ok(())
    }
}

impl Iterator for Entries {
    type Item = Result<Entry, Error>;

    fn next(&mut self) -> Option<Self::Item> {
        loop {
            if let Some(record) = self.pending.next() {
                return Some(Ok(entry_of(record, self.volume)));
            }
            if self.done {
                return None;
            }
            match self.read_batch() {
                Ok(Some(records)) => self.pending = records.into_iter(),
                Ok(None) => {
                    self.done = true;
                    return self.check_still_present().err().map(Err);
                }
                Err(e) => {
                    self.done = true;
                    return Some(Err(e));
                }
            }
        }
    }
}

fn entry_of(record: Record, volume: Option<u64>) -> Entry {
    let kind = match classify(record.attributes, record.reparse_tag.unwrap_or(0)) {
        Reparse::Surrogate => EntryKind::Link,
        _ if record.attributes & FILE_ATTRIBUTE_DIRECTORY != 0 => EntryKind::Directory,
        _ => EntryKind::File,
    };
    Entry {
        name: OsString::from_wide(&record.name),
        kind,
        metadata: Ok(Metadata {
            size: record.size,
            modified: win32::system_time(record.modified),
            native: Native {
                attributes: record.attributes,
                reparse_tag: record.reparse_tag,
                created: win32::system_time(record.created),
                identity: volume.and_then(|volume| Identity::new(volume, record.file_id)),
            },
        }),
    }
}

/// Opens `name` inside `parent`. Pass `FILE_OPEN_REPARSE_POINT` in `options` to open a
/// reparse point itself instead of following it.
fn open_relative(
    parent: &OwnedHandle,
    name: &[u16],
    access: u32,
    disposition: u32,
    options: u32,
) -> Result<OwnedHandle, Error> {
    let bytes = u16::try_from(size_of_val(name)).map_err(|_| Error::InvalidName)?;
    let object_name = UNICODE_STRING {
        Length: bytes,
        MaximumLength: bytes,
        Buffer: name.as_ptr().cast_mut(),
    };
    let object_attributes = OBJECT_ATTRIBUTES {
        Length: size_of::<OBJECT_ATTRIBUTES>() as u32,
        RootDirectory: parent.as_raw_handle(),
        ObjectName: &object_name,
        Attributes: OBJ_CASE_INSENSITIVE,
        SecurityDescriptor: null(),
        SecurityQualityOfService: null(),
    };
    let mut handle = null_mut();
    // SAFETY: an all-zero `IO_STATUS_BLOCK` is valid.
    let mut status_block: IO_STATUS_BLOCK = unsafe { zeroed() };
    // SAFETY: every pointer refers to a live local or to `name` for the whole
    // synchronous call, which does not write through `object_name.Buffer`.
    let status = unsafe {
        NtCreateFile(
            &mut handle,
            access,
            &object_attributes,
            &mut status_block,
            null(),
            0,
            SHARE,
            disposition,
            options | FILE_OPEN_FOR_BACKUP_INTENT | FILE_SYNCHRONOUS_IO_NONALERT,
            null(),
            0,
        )
    };
    if status == STATUS_DELETE_PENDING {
        return Err(Error::NotFound);
    }
    if status < 0 {
        // SAFETY: a pure status code conversion.
        return Err(error_from_code(unsafe { RtlNtStatusToDosError(status) }));
    }
    // SAFETY: on success `handle` is a new handle that nothing else owns.
    Ok(unsafe { OwnedHandle::from_raw_handle(handle) })
}

/// A new handle to the same object. `follow_cloud` lets the cloud provider
/// process its reparse point.
fn reopen(handle: &OwnedHandle, follow_cloud: bool) -> Result<OwnedHandle, Error> {
    // `ReOpenFile` is denied on directory handles, so reopen through the handle itself.
    let options = if follow_cloud {
        FILE_DIRECTORY_FILE
    } else {
        FILE_DIRECTORY_FILE | FILE_OPEN_REPARSE_POINT
    };
    open_relative(handle, &[], ACCESS, FILE_OPEN, options)
}
/// Fails closed unless a reopened handle is still an acceptable, same object.
fn verify(handle: &OwnedHandle, cloud: bool, expected: Option<Identity>) -> Result<(), Error> {
    match tag_of(handle)?.1 {
        Reparse::None => {}
        Reparse::Cloud if cloud => {}
        Reparse::Surrogate => return Err(Error::Link),
        Reparse::Cloud | Reparse::Other => return Err(unsupported()),
    }
    match expected {
        Some(expected) if identity_of(handle)? != Some(expected) => Err(unverified()),
        None if cloud => Err(unverified()),
        _ => Ok(()),
    }
}

/// # Safety
/// `T` must be the plain-data output structure of `class`.
unsafe fn query<T>(handle: &OwnedHandle, class: FILE_INFO_BY_HANDLE_CLASS) -> Result<T, Error> {
    // SAFETY: the caller guarantees `T` is plain data, for which zero is valid.
    let mut info: T = unsafe { zeroed() };
    // SAFETY: the pointer and size describe `info`.
    let succeeded = unsafe {
        GetFileInformationByHandleEx(
            handle.as_raw_handle(),
            class,
            (&raw mut info).cast::<c_void>(),
            size_of::<T>() as u32,
        )
    };
    if succeeded == 0 {
        return Err(os_error(io::Error::last_os_error()));
    }
    Ok(info)
}

fn tag_of(handle: &OwnedHandle) -> Result<(u32, Reparse), Error> {
    // SAFETY: `FILE_ATTRIBUTE_TAG_INFO` is the output type of this class.
    let info: FILE_ATTRIBUTE_TAG_INFO = unsafe { query(handle, FileAttributeTagInfo)? };
    Ok((
        info.FileAttributes,
        classify(info.FileAttributes, info.ReparseTag),
    ))
}

fn identity_of(handle: &OwnedHandle) -> Result<Option<Identity>, Error> {
    // SAFETY: `FILE_ID_INFO` is the output type of this class.
    let info: FILE_ID_INFO = unsafe { query(handle, FileIdInfo)? };
    Ok(Identity::new(
        info.VolumeSerialNumber,
        info.FileId.Identifier,
    ))
}

fn os_error(error: io::Error) -> Error {
    match error.raw_os_error() {
        Some(code) => error_from_code(code as u32),
        None => error.into(),
    }
}

fn child_name(name: &OsStr) -> Result<Vec<u16>, Error> {
    let name: Vec<u16> = name.encode_wide().collect();
    if win32::valid_child_name(&name) {
        Ok(name)
    } else {
        Err(Error::InvalidName)
    }
}

fn unverified() -> Error {
    Error::Io(io::Error::other("directory identity could not be verified"))
}

fn unsupported() -> Error {
    Error::Io(io::ErrorKind::Unsupported.into())
}
