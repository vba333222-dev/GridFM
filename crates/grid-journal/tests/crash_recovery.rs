//! A copy interrupted by a real process kill is found again from the journal, and its
//! leftover temporary is found and removed by the caller.
#![cfg(any(windows, target_os = "linux"))]

use std::ffi::OsStr;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU32, Ordering};

use grid_fs::copy::find_temporaries;
#[cfg(target_os = "linux")]
use grid_fs::linux::Directory;
#[cfg(windows)]
use grid_fs::windows::Directory;
use grid_journal::{Initiator, ItemStatus, Journal, OperationType, Status};

const CHILD_ENV: &str = "GRID_JOURNAL_CRASH_ROOT";

struct Fixture(PathBuf);

impl Fixture {
    fn new() -> Self {
        static NEXT: AtomicU32 = AtomicU32::new(0);
        let root = std::env::temp_dir().join(format!(
            "grid-journal-test-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir_all(root.join("dest")).unwrap();
        Fixture(root)
    }

    fn database(&self) -> PathBuf {
        self.0.join("journal.db")
    }

    fn dest(&self) -> PathBuf {
        self.0.join("dest")
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// Runs only as the child of `a_killed_copy_is_recovered_from_the_journal`. It records
/// a running copy, leaves a temporary behind, and dies without any cleanup.
#[test]
#[ignore]
fn child_dies_in_the_middle_of_a_copy() {
    let Some(root) = std::env::var_os(CHILD_ENV) else {
        return;
    };
    let root = Path::new(&root);
    let mut journal = Journal::open(root.join("journal.db")).unwrap();
    let operation = journal.begin(OperationType::Copy, Initiator::User).unwrap();
    journal
        .add_item(
            &operation,
            Some(root.join("dest").to_str().unwrap()),
            Some(r#"{"kind":"copy"}"#),
        )
        .unwrap();
    fs::write(root.join("dest").join(".grid-copy-1-1-1.part"), b"half").unwrap();
    std::process::abort();
}

#[test]
fn a_killed_copy_is_recovered_from_the_journal() {
    let fixture = Fixture::new();
    let status = Command::new(std::env::current_exe().unwrap())
        .args(["--ignored", "--exact", "child_dies_in_the_middle_of_a_copy"])
        .env(CHILD_ENV, &fixture.0)
        .output()
        .unwrap()
        .status;
    assert!(!status.success(), "the child was meant to die");

    // A new process opens the same database: the interrupted copy is still there.
    let mut journal = Journal::open(fixture.database()).unwrap();
    let interrupted = journal.interrupted().unwrap();
    assert_eq!(interrupted.len(), 1);
    assert_eq!(interrupted[0].items.len(), 1);
    let destination = interrupted[0].items[0].destination.clone().unwrap();
    assert_eq!(Path::new(&destination), fixture.dest());

    // The journal points at the directory; the caller finds and removes the leftover.
    let directory = Directory::open(&destination).unwrap();
    let leftovers = find_temporaries(&directory).unwrap();
    assert_eq!(leftovers, [OsStr::new(".grid-copy-1-1-1.part")]);
    for name in &leftovers {
        directory.remove_file(name).unwrap();
    }
    assert!(find_temporaries(&directory).unwrap().is_empty());

    journal.abandon(&interrupted[0].operation_id).unwrap();
    assert!(journal.interrupted().unwrap().is_empty());
}

#[test]
fn committed_work_survives_reopening_the_file() {
    let fixture = Fixture::new();
    let id = {
        let mut journal = Journal::open(fixture.database()).unwrap();
        let operation = journal.begin(OperationType::Copy, Initiator::User).unwrap();
        let item = journal.add_item(&operation, None, None).unwrap();
        journal
            .complete_item(&item, ItemStatus::Succeeded, None, Some(7))
            .unwrap();
        journal.finish(&operation, Status::Succeeded).unwrap();
        operation
    };
    let mut journal = Journal::open(fixture.database()).unwrap();
    assert!(journal.interrupted().unwrap().is_empty());
    assert!(
        journal.finish(&id, Status::Failed).is_err(),
        "the finished operation was kept"
    );
}
