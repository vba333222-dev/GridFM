//! Native Windows tests. Compiling them proves nothing; run them on Windows.
#![cfg(windows)]

use std::ffi::{OsStr, OsString};
use std::fs;
use std::os::windows::ffi::OsStringExt;
use std::os::windows::fs::symlink_file;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU32, Ordering};

use grid_fs::windows::{Directory, Entry};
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

/// Junctions need no special privilege, unlike symbolic links.
fn junction(link: &Path, target: &Path) {
    let status = Command::new("cmd")
        .args(["/C", "mklink", "/J"])
        .arg(link)
        .arg(target)
        .status()
        .unwrap();
    assert!(status.success());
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
fn lists_immediate_children_with_metadata_repeatably() {
    let fixture = Fixture::new();
    let directory = Directory::open(&fixture.0).unwrap();
    assert!(list(&directory).is_empty());

    fs::write(fixture.path("file"), b"hello").unwrap();
    fs::create_dir(fixture.path("sub")).unwrap();
    fs::write(fixture.path(r"sub\nested"), b"x").unwrap();

    let entries = list(&directory);
    assert_eq!(names(&directory), ["file", "sub"]);
    assert_eq!(entries[0].kind, EntryKind::File);
    assert_eq!(entries[1].kind, EntryKind::Directory);
    let file = entries[0].metadata.as_ref().unwrap();
    assert_eq!(file.size, Some(5));
    assert!(file.modified.is_some());
    assert!(file.native.identity.is_some());
    assert_eq!(file.native.reparse_tag, None);

    // Two listings of one handle must not share a cursor.
    let mut first = directory.entries().unwrap();
    first.next().unwrap().unwrap();
    assert_eq!(list(&directory).len(), 2);
    assert_eq!(first.count(), 1);
}

#[test]
fn large_directory_is_listed_completely() {
    let fixture = Fixture::new();
    for i in 0..3000 {
        fs::write(fixture.path(&format!("entry-{i:05}")), b"").unwrap();
    }
    assert_eq!(list(&Directory::open(&fixture.0).unwrap()).len(), 3000);
}

#[test]
fn junctions_are_reported_and_never_followed() {
    let fixture = Fixture::new();
    let outside = Fixture::new();
    fs::write(outside.path("secret"), b"").unwrap();
    junction(&fixture.path("link"), &outside.0);

    let directory = Directory::open(&fixture.0).unwrap();
    assert_eq!(list(&directory)[0].kind, EntryKind::Link);
    assert!(matches!(
        directory.open_child(OsStr::new("link")),
        Err(Error::Link)
    ));
    for suffix in ["link", r"link\", r"link\.", "link/"] {
        assert!(
            matches!(Directory::open(fixture.path(suffix)), Err(Error::Link)),
            "{suffix}"
        );
    }
}

#[test]
fn file_symlinks_are_links() {
    let fixture = Fixture::new();
    fs::write(fixture.path("target"), b"").unwrap();
    if let Err(e) = symlink_file(fixture.path("target"), fixture.path("link")) {
        eprintln!("skipped: cannot create symbolic links: {e}");
        return;
    }
    let directory = Directory::open(&fixture.0).unwrap();
    assert_eq!(list(&directory)[0].kind, EntryKind::Link);
    assert!(matches!(
        directory.open_child(OsStr::new("link")),
        Err(Error::Link)
    ));
}

#[test]
fn child_names_cannot_escape_or_address_streams() {
    let fixture = Fixture::new();
    fs::create_dir_all(fixture.path(r"a\b")).unwrap();
    let directory = Directory::open(&fixture.0).unwrap();
    for name in [
        "",
        ".",
        "..",
        r"a\b",
        "a/b",
        r"\",
        "a:stream",
        "a::$INDEX_ALLOCATION",
    ] {
        assert!(
            matches!(
                directory.open_child(OsStr::new(name)),
                Err(Error::InvalidName)
            ),
            "{name:?}"
        );
    }
    let child = directory.open_child(OsStr::new("a")).unwrap();
    assert_eq!(names(&child), ["b"]);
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
fn preserves_names_that_are_not_valid_unicode() {
    let fixture = Fixture::new();
    let name = OsString::from_wide(&[u16::from(b'a'), 0xD800]);
    fs::create_dir(fixture.0.join(&name)).unwrap();

    let directory = Directory::open(&fixture.0).unwrap();
    assert_eq!(names(&directory), std::slice::from_ref(&name));
    assert!(list(&directory.open_child(&name).unwrap()).is_empty());
}

#[test]
fn renaming_the_path_does_not_redirect_an_open_handle() {
    let fixture = Fixture::new();
    let outside = Fixture::new();
    fs::write(outside.path("secret"), b"").unwrap();
    fs::create_dir(fixture.path("scope")).unwrap();
    fs::write(fixture.path(r"scope\mine"), b"").unwrap();
    let directory = Directory::open(fixture.path("scope")).unwrap();

    fs::rename(fixture.path("scope"), fixture.path("moved")).unwrap();
    junction(&fixture.path("scope"), &outside.0);

    assert_eq!(names(&directory), ["mine"]);
}

#[test]
fn removed_directory_is_not_reported_as_empty() {
    let fixture = Fixture::new();
    fs::create_dir(fixture.path("gone")).unwrap();
    let directory = Directory::open(fixture.path("gone")).unwrap();
    fs::remove_dir(fixture.path("gone")).unwrap();

    // Which step reports it is to be established on Windows.
    match directory.entries() {
        Err(e) => assert!(matches!(e, Error::NotFound), "{e:?}"),
        Ok(mut entries) => {
            let first = entries.next();
            assert!(matches!(first, Some(Err(Error::NotFound))), "{first:?}");
            assert!(entries.next().is_none());
        }
    }
}

#[test]
fn open_file_reads_regular_files_only() {
    use std::io::Read;

    let fixture = Fixture::new();
    fs::write(fixture.path("file"), b"hello").unwrap();
    fs::create_dir(fixture.path("dir")).unwrap();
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
        directory.open_file(OsStr::new("missing")),
        Err(Error::NotFound)
    ));
    for name in ["", ".", "..", r"a\b", "file:stream"] {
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
fn open_file_never_follows_links() {
    let fixture = Fixture::new();
    fs::write(fixture.path("target"), b"secret").unwrap();
    fs::create_dir(fixture.path("real")).unwrap();
    junction(&fixture.path("junction"), &fixture.path("real"));
    let directory = Directory::open(&fixture.0).unwrap();
    assert!(matches!(
        directory.open_file(OsStr::new("junction")),
        Err(Error::Link)
    ));
    if symlink_file(fixture.path("target"), fixture.path("link")).is_ok() {
        assert!(matches!(
            directory.open_file(OsStr::new("link")),
            Err(Error::Link)
        ));
    } else {
        eprintln!("skipped: cannot create symbolic links");
    }
}

#[test]
fn open_file_does_not_block_other_programs() {
    let fixture = Fixture::new();
    fs::write(fixture.path("file"), b"one").unwrap();
    let directory = Directory::open(&fixture.0).unwrap();
    let _open = directory.open_file(OsStr::new("file")).unwrap();
    // Writing and deleting while it is open must still be allowed.
    fs::write(fixture.path("file"), b"two").unwrap();
    fs::remove_file(fixture.path("file")).unwrap();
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
