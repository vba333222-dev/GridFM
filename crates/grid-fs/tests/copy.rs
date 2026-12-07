//! Safe-copy tests. Compiling them proves nothing; run them on the target OS.
#![cfg(any(windows, target_os = "linux"))]

use std::ffi::OsStr;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::time::{Duration, UNIX_EPOCH};

use grid_fs::Error;
use grid_fs::copy::{Options, Report, Status, copy_file};
#[cfg(target_os = "linux")]
use grid_fs::linux::Directory;
#[cfg(windows)]
use grid_fs::windows::Directory;

/// A private fixture with a `source` and a `dest` directory, removed on drop.
struct Fixture {
    root: PathBuf,
    source: Directory,
    dest: Directory,
}

impl Fixture {
    fn new() -> Self {
        static NEXT: AtomicU32 = AtomicU32::new(0);
        let root = std::env::temp_dir().join(format!(
            "grid-fs-copy-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir_all(root.join("source")).unwrap();
        fs::create_dir_all(root.join("dest")).unwrap();
        let source = Directory::open(root.join("source")).unwrap();
        let dest = Directory::open(root.join("dest")).unwrap();
        Fixture { root, source, dest }
    }

    fn source(&self, name: &str) -> PathBuf {
        self.root.join("source").join(name)
    }

    fn dest(&self, name: &str) -> PathBuf {
        self.root.join("dest").join(name)
    }

    /// Names in the destination directory, so leftovers are visible.
    fn dest_names(&self) -> Vec<String> {
        let mut names: Vec<String> = fs::read_dir(self.root.join("dest"))
            .unwrap()
            .map(|e| e.unwrap().file_name().into_string().unwrap())
            .collect();
        names.sort();
        names
    }

    fn copy(&self, source: &str, dest: &str) -> Report {
        self.copy_with(
            source,
            dest,
            &Options::default(),
            &AtomicBool::new(false),
            |_| {},
        )
    }

    fn copy_with(
        &self,
        source: &str,
        dest: &str,
        options: &Options,
        cancel: &AtomicBool,
        progress: impl FnMut(u64),
    ) -> Report {
        copy_file(
            &self.source,
            OsStr::new(source),
            &self.dest,
            OsStr::new(dest),
            options,
            cancel,
            progress,
        )
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}

fn hex(digest: [u8; 32]) -> String {
    digest.iter().map(|b| format!("{b:02x}")).collect()
}

#[test]
fn copies_content_and_modified_time() {
    let fixture = Fixture::new();
    // Longer than one buffer, and not a multiple of it.
    fs::write(fixture.source("file"), vec![b'a'; 1_000_000]).unwrap();
    let modified = UNIX_EPOCH + Duration::from_secs(1_500_000_000);
    OpenOptions::new()
        .write(true)
        .open(fixture.source("file"))
        .unwrap()
        .set_modified(modified)
        .unwrap();

    let report = fixture.copy("file", "copy");

    let Status::Completed { digest } = report.status else {
        panic!("not completed: {:?}", report.status);
    };
    assert_eq!(
        hex(digest),
        "cdc76e5c9914fb9281a1c7e284d73e67f1809a48a497200e046d39ccc7112cd0"
    );
    assert_eq!(report.bytes, 1_000_000);
    assert!(report.verified);
    assert!(report.temporary_removed);
    assert_eq!(
        fs::read(fixture.dest("copy")).unwrap(),
        vec![b'a'; 1_000_000]
    );
    let copied = fs::metadata(fixture.dest("copy"))
        .unwrap()
        .modified()
        .unwrap();
    let difference = copied
        .duration_since(modified)
        .unwrap_or_else(|e| e.duration());
    assert!(difference < Duration::from_secs(2), "{difference:?}");
    assert_eq!(fixture.dest_names(), ["copy"], "no temporary left behind");
    assert_eq!(fs::read(fixture.source("file")).unwrap().len(), 1_000_000);
}

#[test]
fn copies_an_empty_file() {
    let fixture = Fixture::new();
    fs::write(fixture.source("empty"), b"").unwrap();
    let report = fixture.copy("empty", "empty");
    assert!(
        matches!(report.status, Status::Completed { .. }),
        "{report:?}"
    );
    assert_eq!(fs::read(fixture.dest("empty")).unwrap(), b"");
}

#[test]
fn skipping_verification_is_reported() {
    let fixture = Fixture::new();
    fs::write(fixture.source("file"), b"abc").unwrap();
    let options = Options { verify: false };
    let report = fixture.copy_with("file", "copy", &options, &AtomicBool::new(false), |_| {});
    assert!(
        matches!(report.status, Status::Completed { .. }),
        "{report:?}"
    );
    assert!(!report.verified);
}

#[test]
fn never_replaces_an_existing_name() {
    let fixture = Fixture::new();
    fs::write(fixture.source("file"), b"new").unwrap();
    fs::write(fixture.dest("taken"), b"keep").unwrap();

    let report = fixture.copy("file", "taken");

    assert!(matches!(report.status, Status::Failed(Error::Exists)));
    assert_eq!(fs::read(fixture.dest("taken")).unwrap(), b"keep");
    assert_eq!(fixture.dest_names(), ["taken"]);
}

#[test]
fn never_replaces_an_existing_directory() {
    let fixture = Fixture::new();
    fs::write(fixture.source("file"), b"new").unwrap();
    fs::create_dir(fixture.dest("taken")).unwrap();
    let report = fixture.copy("file", "taken");
    assert!(matches!(report.status, Status::Failed(Error::Exists)));
    assert_eq!(fixture.dest_names(), ["taken"]);
}

#[test]
fn cancellation_leaves_no_destination_and_no_temporary() {
    let fixture = Fixture::new();
    fs::write(fixture.source("big"), vec![1u8; 8 * 1024 * 1024]).unwrap();
    let cancel = AtomicBool::new(false);

    let report = fixture.copy_with("big", "copy", &Options::default(), &cancel, |bytes| {
        if bytes >= 1024 * 1024 {
            cancel.store(true, Ordering::Relaxed);
        }
    });

    assert!(matches!(report.status, Status::Cancelled));
    assert!(report.bytes >= 1024 * 1024 && report.bytes < 8 * 1024 * 1024);
    assert!(report.temporary_removed);
    assert!(!report.verified);
    assert!(
        fixture.dest_names().is_empty(),
        "{:?}",
        fixture.dest_names()
    );
}

#[test]
fn a_source_that_changes_during_the_copy_is_not_published() {
    let fixture = Fixture::new();
    fs::write(fixture.source("file"), vec![1u8; 2 * 1024 * 1024]).unwrap();
    let path = fixture.source("file");
    let mut changed = false;

    let report = fixture.copy_with(
        "file",
        "copy",
        &Options::default(),
        &AtomicBool::new(false),
        |_| {
            if !changed {
                changed = true;
                let mut file = OpenOptions::new().append(true).open(&path).unwrap();
                file.write_all(b"more").unwrap();
            }
        },
    );

    assert!(matches!(
        report.status,
        Status::Failed(Error::SourceChanged)
    ));
    assert!(report.temporary_removed);
    assert!(fixture.dest_names().is_empty());
}

#[test]
fn a_stale_temporary_is_neither_reused_nor_removed() {
    let fixture = Fixture::new();
    fs::write(fixture.source("file"), b"abc").unwrap();
    fs::write(fixture.dest(".grid-copy-stale.part"), b"stale").unwrap();

    let report = fixture.copy("file", "copy");

    assert!(
        matches!(report.status, Status::Completed { .. }),
        "{report:?}"
    );
    assert_eq!(fs::read(fixture.dest("copy")).unwrap(), b"abc");
    assert_eq!(
        fs::read(fixture.dest(".grid-copy-stale.part")).unwrap(),
        b"stale"
    );
}

#[test]
fn bad_sources_and_names_create_nothing() {
    let fixture = Fixture::new();
    fs::write(fixture.source("file"), b"abc").unwrap();
    fs::create_dir(fixture.source("dir")).unwrap();

    assert!(matches!(
        fixture.copy("missing", "copy").status,
        Status::Failed(Error::NotFound)
    ));
    assert!(matches!(
        fixture.copy("dir", "copy").status,
        Status::Failed(Error::NotAFile)
    ));
    for name in ["", ".", "..", "a/b"] {
        assert!(
            matches!(
                fixture.copy("file", name).status,
                Status::Failed(Error::InvalidName)
            ),
            "{name:?}"
        );
        assert!(
            matches!(
                fixture.copy(name, "copy").status,
                Status::Failed(Error::InvalidName)
            ),
            "{name:?}"
        );
    }
    assert!(fixture.dest_names().is_empty());
}
