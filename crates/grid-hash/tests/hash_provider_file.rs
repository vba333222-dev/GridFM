//! Hashing a file opened through the filesystem provider.
#![cfg(any(windows, target_os = "linux"))]

use std::ffi::OsStr;
use std::fs;
use std::sync::atomic::AtomicBool;

#[cfg(target_os = "linux")]
use grid_fs::linux::Directory;
#[cfg(windows)]
use grid_fs::windows::Directory;
use grid_hash::{Algorithm, Status, sha256};

#[test]
fn hashes_a_file_opened_through_the_provider() {
    let dir = std::env::temp_dir().join(format!("grid-hash-test-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    // Longer than one buffer, so the streaming path is exercised.
    fs::write(dir.join("file"), vec![b'a'; 1_000_000]).unwrap();

    let directory = Directory::open(&dir).unwrap();
    let file = directory.open_file(OsStr::new("file")).unwrap();
    let report = sha256(file, &AtomicBool::new(false), |_| {});

    fs::remove_dir_all(&dir).unwrap();
    assert_eq!(report.algorithm, Algorithm::Sha256);
    assert_eq!(report.size, 1_000_000);
    let Status::Completed { digest } = report.status else {
        panic!("not completed: {:?}", report.status);
    };
    let hex: String = digest.iter().map(|b| format!("{b:02x}")).collect();
    assert_eq!(
        hex,
        "cdc76e5c9914fb9281a1c7e284d73e67f1809a48a497200e046d39ccc7112cd0"
    );
}
