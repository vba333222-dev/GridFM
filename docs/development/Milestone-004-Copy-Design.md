# Milestone 004: Safe File Copy Design

| Field | Value |
|---|---|
| Status | **Approved** (D1-D4 as recommended in section 1); implemented; verified on Windows 11 only, Linux compile-checked |
| Scope | Copy of one regular file into a selected directory on the same OS. No move, delete-to-trash, batch, journal, UI or FFI |
| Related | FR-FILE-001, FR-FILE-004, FR-FILE-005, FR-FILE-006, FR-FILE-009; AGENTS.md section 5; ADR-0005 |

This is the first write operation. The existing providers and the `grid-fs` crate description
are read-only; this milestone ends that, so the crate documentation must say so.

## 1. Decisions needed

| ID | Question | Recommendation |
|---|---|---|
| D1 | Where does the copy logic live? | In `grid-fs` (Architecture.md lists safe copy there). It depends on `grid-hash`. The `grid-hash` integration test moves into `grid-fs/tests` to avoid a dev-dependency cycle. |
| D2 | Verify the copy by re-reading the destination? | Yes by default, with a caller option to skip. The hash of the bytes written is taken in the same pass as the copy; verification re-hashes the destination file and compares. Costs one extra read. |
| D3 | Behaviour on a name conflict | Fail with `Error::Exists`, never replace. Skip, keep-both, and review policies belong to the caller (FR-FILE-004). Replace is deferred until it can be previewed and confirmed. |
| D4 | What is preserved? | File content and modified time only. Permissions follow the destination default. ACLs, extended attributes, alternate data streams, hard links and sparse layout are not copied, and the result says so. |

## 2. Algorithm

1. Open the source with `Directory::open_file`. Links, directories and special files are already
   refused. Record its size and modified time from the opened handle.
2. Validate the destination name as one component. Create the temporary file
   `.grid-copy-<random>.part` in the destination directory with create-new semantics. This
   never opens an existing file.
3. Stream source to temporary file with one bounded buffer. Hash the bytes as they are read.
   Check `cancel` before every read. Report progress after every write.
4. Revalidate the source: size and modified time from the same handle must equal step 1. If not,
   fail with `SourceChanged`.
5. Flush the temporary file to disk, and set its modified time to the source's.
6. If D2 is on, re-read the temporary file and compare its hash with the source hash. A mismatch
   fails with `VerifyFailed`.
7. Publish with a rename that fails if the target exists:
   - Windows: `NtSetInformationFile` with `FileRenameInformationEx` and no replace flag,
     relative to the destination handle.
   - Linux: `renameat2` with `RENAME_NOREPLACE`.
   If the filesystem cannot do a no-replace rename, fail with `Unsupported`. There is no
   check-then-rename fallback because it reintroduces a silent-overwrite race.
8. On any failure or cancellation, delete the temporary file this call created, and report whether
   that succeeded. No other file is ever deleted.

The destination name never exists in a half-written state: it either does not exist or holds the
complete, verified copy.

## 3. Provider additions

New methods on both `Directory` types. Each takes a single-component name and refuses links.

- `create_file(name) -> File`: create-new, write-only, never follows a link.
- `rename_no_replace(from, to)`.
- `remove_file(name)`: used only for this call's temporary file.

## 4. Result

```text
CopyReport {
    bytes: u64,                  // bytes written to the temporary file
    status: Completed { digest } | Cancelled | Failed(Error),
    verified: bool,              // only true if D2 ran and matched
    temporary_removed: bool,     // false means a .part file may remain
}
```

New errors: `Exists`, `SourceChanged`, `VerifyFailed`. Errors carry no paths or names.
The report holds no file contents, so it can be written to the future operation journal.

## 5. Limitations

- **Crash during copy:** leaves a `.grid-copy-*.part` file. Nothing reuses or deletes it
  automatically. Recovery belongs to the journal milestone.
- **Same OS only:** Linux-to-Windows or provider-to-provider copy is out of scope.
- **Not atomic across volumes:** this design does not use a cross-volume rename. The data is
  copied into the destination directory first, so the final rename is on one volume.
- **`SourceChanged` is a detection, not a lock:** a change between the last read and the check
  cannot be prevented, only reported by the size and time comparison, which a same-size,
  same-timestamp rewrite can defeat.
- **Windows cloud placeholders** are refused as sources, as for `open_file`.
- **Free space** is not checked in advance. A full disk fails the write and the temporary file
  is removed.

## 6. Tests required

| Case | Expectation |
|---|---|
| Success | Content and modified time equal; temporary file gone; digest matches |
| Conflict | `Exists`; existing destination bytes unchanged |
| Permission denied | Source unreadable, destination not writable: error, nothing left behind |
| Cancellation | `Cancelled` mid-copy; destination name absent; temporary removed |
| Partial failure | Write error mid-copy leaves no destination and reports cleanup |
| Source changed | `SourceChanged` when size changes during copy |
| Verify failure | Injected corruption is detected; destination absent |
| Leftover `.part` | A stale temporary does not block a later copy or get mistaken for a result |
| Names | Traversal, stream names, reserved names are rejected |
| Large file | Bounded memory over a file much larger than the buffer |
| Source is a link | Refused; the target is not copied |

Fixtures use temporary directories only. Linux tests are compile-checked from Windows and must
be run on Linux before Linux is claimed supported.

## 7. Implementation status

Tests written and passing on Windows 11: success with content and modified time, empty file,
skipped verification, conflict with a file and with a directory, cancellation, source changed
during copy, stale temporary left alone, bad sources and names, an unwritable destination, an
unreadable source (both enforced with real ACLs), a copy corrupted before read-back, and
provider-level no-replace rename, create-new and remove checks. A 1 GiB copy passes as an
ignored test: `cargo test --release -p grid-fs --test copy -- --ignored`.

Not yet tested:

- Access revoked part-way through a copy.
- A write error part-way through (disk full, device removed); there is no way yet to inject one.
- Peak memory is bounded by design (one 64 KiB buffer) but was not measured.
- Linux runtime behaviour, including `RENAME_NOREPLACE`, filesystems that lack it, and the
  Linux permission tests (skipped when the user is not subject to permissions, such as root).
- A same-size, same-timestamp rewrite of the source, which `SourceChanged` cannot see.