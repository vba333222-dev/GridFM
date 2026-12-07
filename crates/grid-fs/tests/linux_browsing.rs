#![cfg(target_os = "linux")]

use std::ffi::{OsStr, OsString};
use std::fs;
use std::os::fd::AsRawFd;
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::{MetadataExt, PermissionsExt, chown, symlink};
use std::os::unix::net::UnixListener;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::{Duration, UNIX_EPOCH};

use grid_fs::linux::{Directory, Entry};
use grid_fs::{EntryKind, Error};

/// A private fixture directory, removed on drop.
struct Fixture(PathBuf);

impl Fixture {
    fn new() -> Self {
        static NEXT: AtomicU32 = AtomicU32::new(0);
        let path = std::env::temp_dir().join(format!(
            "grid-fs-test-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&path).unwrap();
        Fixture(path)
    }

    fn path(&self, name: &str) -> PathBuf {
        self.0.join(name)
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn set_mode(path: &Path, mode: u32) {
    fs::set_permissions(path, fs::Permissions::from_mode(mode)).unwrap();
}

fn list(directory: &Directory) -> Vec<Entry> {
    let mut entries: Vec<Entry> = directory
        .entries()
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap();
    entries.sort_by(|a, b| a.name.cmp(&b.name));
    entries
}

fn names(directory: &Directory) -> Vec<OsString> {
    list(directory).into_iter().map(|e| e.name).collect()
}

#[test]
fn empty_directory_has_no_entries() {
    let fixture = Fixture::new();
    assert!(list(&Directory::open(&fixture.0).unwrap()).is_empty());
}

#[test]
fn lists_only_immediate_children_including_hidden_with_metadata() {
    let fixture = Fixture::new();
    fs::write(fixture.path("file"), b"hello").unwrap();
    fs::write(fixture.path(".hidden"), b"").unwrap();
    fs::create_dir(fixture.path("sub")).unwrap();
    fs::write(fixture.path("sub/nested"), b"x").unwrap();
    // Prefer a group that differs from the owner id, so swapped fields are caught.
    let owner = fs::metadata(fixture.path("file")).unwrap().uid();
    let status = fs::read_to_string("/proc/self/status").unwrap();
    let group = status
        .lines()
        .find_map(|line| line.strip_prefix("Groups:"))
        .and_then(|ids| {
            ids.split_whitespace()
                .map(|id| id.parse::<u32>().unwrap())
                .find(|&id| id != owner)
        });
    chown(fixture.path("file"), None, group).unwrap();
    let expected = fs::metadata(fixture.path("file")).unwrap();
    set_mode(&fixture.path("file"), 0o1640);
    // Before 1970, to cover negative timestamps.
    let modified = UNIX_EPOCH - Duration::new(10, 250);
    fs::File::options()
        .write(true)
        .open(fixture.path("file"))
        .unwrap()
        .set_modified(modified)
        .unwrap();

    let entries = list(&Directory::open(&fixture.0).unwrap());
    let summary: Vec<_> = entries
        .iter()
        .map(|e| (e.name.to_str().unwrap(), e.kind))
        .collect();
    assert_eq!(
        summary,
        [
            (".hidden", EntryKind::File),
            ("file", EntryKind::File),
            ("sub", EntryKind::Directory),
        ]
    );

    let file = entries[1].metadata.as_ref().unwrap();
    assert_eq!(file.size, Some(5));
    assert_eq!(file.native.mode, 0o1640);
    assert_eq!(
        (file.native.uid, file.native.gid),
        (expected.uid(), expected.gid())
    );
    assert_eq!(file.modified, Some(modified));
    assert_eq!(file.native.links, 1);
}

#[test]
fn identifies_special_file_types() {
    let fixture = Fixture::new();
    // Socket paths are length-limited, so bind through a short alias of the fixture.
    let handle = fs::File::open(&fixture.0).unwrap();
    let alias = format!("/proc/self/fd/{}/socket", handle.as_raw_fd());
    let _listener = UnixListener::bind(alias).unwrap();
    rustix::fs::mkfifoat(
        rustix::fs::CWD,
        fixture.path("fifo"),
        rustix::fs::Mode::RUSR,
    )
    .unwrap();

    let kinds: Vec<_> = list(&Directory::open(&fixture.0).unwrap())
        .iter()
        .map(|e| e.kind)
        .collect();
    assert_eq!(kinds, [EntryKind::Fifo, EntryKind::Socket]);

    // Must fail immediately rather than block waiting for a writer.
    assert!(matches!(
        Directory::open(fixture.path("fifo")),
        Err(Error::NotADirectory)
    ));

    let dev = list(&Directory::open("/dev").unwrap());
    let null = dev.iter().find(|e| e.name == "null").unwrap();
    assert_eq!(null.kind, EntryKind::CharDevice);
}

#[test]
fn symlinks_are_reported_and_never_followed() {
    let fixture = Fixture::new();
    let outside = Fixture::new();
    fs::write(outside.path("secret"), b"secret").unwrap();
    symlink(&outside.0, fixture.path("to_dir")).unwrap();
    symlink(outside.path("secret"), fixture.path("to_file")).unwrap();
    symlink("nowhere", fixture.path("dangling")).unwrap();

    let directory = Directory::open(&fixture.0).unwrap();
    let entries = list(&directory);
    assert!(entries.iter().all(|e| e.kind == EntryKind::Link));
    let dangling = entries[0].metadata.as_ref().unwrap();
    assert_eq!(dangling.size, Some("nowhere".len() as u64));

    for name in ["to_dir", "to_file", "dangling"] {
        assert!(matches!(
            directory.open_child(OsStr::new(name)),
            Err(Error::Link)
        ));
    }
    for suffix in ["to_dir", "to_dir/", "to_dir/.", "to_dir//"] {
        assert!(
            matches!(Directory::open(fixture.path(suffix)), Err(Error::Link)),
            "{suffix}"
        );
    }
}

#[test]
fn child_names_cannot_escape_the_scope() {
    let fixture = Fixture::new();
    fs::create_dir_all(fixture.path("a/b")).unwrap();
    let directory = Directory::open(&fixture.0).unwrap();

    for name in [
        &b""[..],
        b".",
        b"..",
        b"a/b",
        b"/",
        b"/etc",
        b"a/..",
        b"a\0",
    ] {
        assert!(
            matches!(
                directory.open_child(OsStr::from_bytes(name)),
                Err(Error::InvalidName)
            ),
            "{name:?}"
        );
    }
    let child = directory.open_child(OsStr::new("a")).unwrap();
    assert_eq!(names(&child), ["b"]);
}

#[test]
fn replacing_the_path_does_not_redirect_an_open_handle() {
    let fixture = Fixture::new();
    let outside = Fixture::new();
    fs::write(outside.path("secret"), b"").unwrap();
    fs::create_dir(fixture.path("scope")).unwrap();
    fs::write(fixture.path("scope/mine"), b"").unwrap();
    let directory = Directory::open(fixture.path("scope")).unwrap();

    fs::rename(fixture.path("scope"), fixture.path("moved")).unwrap();
    symlink(&outside.0, fixture.path("scope")).unwrap();

    assert_eq!(names(&directory), ["mine"]);
}

#[test]
fn missing_and_non_directory_paths_are_errors() {
    let fixture = Fixture::new();
    fs::write(fixture.path("file"), b"").unwrap();
    let directory = Directory::open(&fixture.0).unwrap();

    assert!(matches!(
        Directory::open(fixture.path("missing")),
        Err(Error::NotFound)
    ));
    assert!(matches!(Directory::open(""), Err(Error::NotFound)));
    assert!(matches!(
        directory.open_child(OsStr::new("missing")),
        Err(Error::NotFound)
    ));
    assert!(matches!(
        Directory::open(fixture.path("file")),
        Err(Error::NotADirectory)
    ));
    assert!(matches!(
        directory.open_child(OsStr::new("file")),
        Err(Error::NotADirectory)
    ));
}

#[test]
fn permission_failures_are_reported() {
    let fixture = Fixture::new();
    let locked = fixture.path("locked");
    fs::create_dir(&locked).unwrap();
    set_mode(&locked, 0o000);

    if fs::read_dir(&locked).is_ok() {
        set_mode(&locked, 0o700);
        eprintln!("skipped: this user bypasses directory permissions");
        return;
    }
    let unreadable = Directory::open(&locked);
    // Readable but not searchable: opens, but cannot be listed.
    set_mode(&locked, 0o400);
    let unsearchable = Directory::open(&locked).and_then(|d| d.entries().map(|_| ()));
    set_mode(&locked, 0o700);

    assert!(matches!(unreadable, Err(Error::PermissionDenied)));
    assert!(matches!(unsearchable, Err(Error::PermissionDenied)));
}

#[test]
fn preserves_non_utf8_names() {
    let fixture = Fixture::new();
    let name = OsStr::from_bytes(b"caf\xe9-\xff");
    fs::create_dir(fixture.0.join(name)).unwrap();

    let directory = Directory::open(&fixture.0).unwrap();
    assert_eq!(names(&directory), [name]);
    assert!(list(&directory.open_child(name).unwrap()).is_empty());
}

#[test]
fn entries_vanishing_during_enumeration_are_reported_not_fatal() {
    let fixture = Fixture::new();
    for i in 0..5 {
        fs::write(fixture.path(&i.to_string()), b"").unwrap();
    }
    let directory = Directory::open(&fixture.0).unwrap();
    let mut entries = directory.entries().unwrap();
    // The first call buffers all names; deleting afterwards forces the race.
    entries.next().unwrap().unwrap();
    for i in 0..5 {
        fs::remove_file(fixture.path(&i.to_string())).unwrap();
    }

    let rest: Vec<Entry> = entries.collect::<Result<_, _>>().unwrap();
    assert_eq!(rest.len(), 4);
    for entry in rest {
        assert_eq!(entry.kind, EntryKind::File);
        assert!(matches!(entry.metadata, Err(Error::NotFound)));
    }
}

#[test]
fn removed_directory_is_not_reported_as_empty() {
    let fixture = Fixture::new();
    fs::create_dir(fixture.path("gone")).unwrap();
    let directory = Directory::open(fixture.path("gone")).unwrap();
    fs::remove_dir(fixture.path("gone")).unwrap();

    let mut entries = directory.entries().unwrap();
    assert!(matches!(entries.next(), Some(Err(Error::NotFound))));
    assert!(entries.next().is_none());
    assert!(entries.next().is_none());
}

#[test]
fn directory_removed_during_listing_ends_with_an_error() {
    let fixture = Fixture::new();
    fs::create_dir(fixture.path("gone")).unwrap();
    // More than one kernel read batch, so the listing is cut short.
    for i in 0..2000 {
        fs::write(fixture.path(&format!("gone/{i:05}")), b"").unwrap();
    }
    let directory = Directory::open(fixture.path("gone")).unwrap();
    let mut entries = directory.entries().unwrap();
    entries.next().unwrap().unwrap();
    fs::remove_dir_all(fixture.path("gone")).unwrap();

    // Bounded, so an iterator that never finishes fails instead of exhausting memory.
    let mut rest: Vec<_> = entries.take(3000).collect();
    assert!(matches!(rest.pop(), Some(Err(Error::NotFound))));
    assert!(rest.iter().all(Result::is_ok));
}

#[test]
fn large_directory_is_listed_completely() {
    let fixture = Fixture::new();
    // Enough to require several kernel read batches.
    for i in 0..3000 {
        fs::write(fixture.path(&format!("entry-{i:05}")), b"").unwrap();
    }
    assert_eq!(list(&Directory::open(&fixture.0).unwrap()).len(), 3000);
}

#[test]
fn open_file_reads_regular_files_only() {
    use std::io::Read;
    use std::os::unix::fs::symlink;

    let fixture = Fixture::new();
    fs::write(fixture.path("file"), b"hello").unwrap();
    fs::create_dir(fixture.path("dir")).unwrap();
    symlink(fixture.path("file"), fixture.path("link")).unwrap();
    rustix::fs::mknodat(
        rustix::fs::CWD,
        fixture.path("fifo"),
        rustix::fs::FileType::Fifo,
        rustix::fs::Mode::RUSR | rustix::fs::Mode::WUSR,
        0,
    )
    .unwrap();
    let directory = Directory::open(&fixture.0).unwrap();

    let mut content = String::new();
    directory
        .open_file(OsStr::new("file"))
        .unwrap()
        .read_to_string(&mut content)
        .unwrap();
    assert_eq!(content, "hello");

    assert!(matches!(
        directory.open_file(OsStr::new("dir")),
        Err(Error::NotAFile)
    ));
    assert!(matches!(
        directory.open_file(OsStr::new("fifo")),
        Err(Error::NotAFile)
    ));
    assert!(matches!(
        directory.open_file(OsStr::new("link")),
        Err(Error::Link)
    ));
    assert!(matches!(
        directory.open_file(OsStr::new("missing")),
        Err(Error::NotFound)
    ));
    for name in ["", ".", "..", "a/b"] {
        assert!(
            matches!(
                directory.open_file(OsStr::new(name)),
                Err(Error::InvalidName)
            ),
            "{name:?}"
        );
    }
}

#[test]
fn rename_no_replace_never_overwrites() {
    let fixture = Fixture::new();
    fs::write(fixture.path("a"), b"first").unwrap();
    fs::write(fixture.path("b"), b"second").unwrap();
    fs::create_dir(fixture.path("dir")).unwrap();
    let directory = Directory::open(&fixture.0).unwrap();

    assert!(matches!(
        directory.rename_no_replace(OsStr::new("a"), OsStr::new("b")),
        Err(Error::Exists)
    ));
    assert!(matches!(
        directory.rename_no_replace(OsStr::new("a"), OsStr::new("dir")),
        Err(Error::Exists)
    ));
    assert_eq!(fs::read(fixture.path("a")).unwrap(), b"first");
    assert_eq!(fs::read(fixture.path("b")).unwrap(), b"second");

    directory
        .rename_no_replace(OsStr::new("a"), OsStr::new("c"))
        .unwrap();
    assert!(!fixture.path("a").exists());
    assert_eq!(fs::read(fixture.path("c")).unwrap(), b"first");
    assert!(matches!(
        directory.rename_no_replace(OsStr::new("c"), OsStr::new("..")),
        Err(Error::InvalidName)
    ));
}

#[test]
fn create_file_never_opens_an_existing_name_and_remove_file_spares_directories() {
    use std::io::Write;

    let fixture = Fixture::new();
    fs::write(fixture.path("old"), b"keep").unwrap();
    fs::create_dir(fixture.path("dir")).unwrap();
    let directory = Directory::open(&fixture.0).unwrap();

    assert!(matches!(
        directory.create_file(OsStr::new("old")),
        Err(Error::Exists)
    ));
    assert_eq!(fs::read(fixture.path("old")).unwrap(), b"keep");
    let mut created = directory.create_file(OsStr::new("new")).unwrap();
    created.write_all(b"x").unwrap();
    drop(created);
    assert_eq!(fs::read(fixture.path("new")).unwrap(), b"x");

    assert!(matches!(
        directory.remove_file(OsStr::new("dir")),
        Err(Error::NotAFile)
    ));
    assert!(fixture.path("dir").is_dir());
    directory.remove_file(OsStr::new("new")).unwrap();
    assert!(!fixture.path("new").exists());
}
