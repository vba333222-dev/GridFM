# GRID File Manager: Milestone 004 Handoff

| Field | Value |
|---|---|
| Date | 2026-12-08 |
| Supersedes | `GRID-Milestone-002-Handoff.md` (its "Windows never run" status is obsolete) |
| Status | Windows 11 validated for everything below; Linux **compile-checked only** |

## 1. Where the project stands

Library crates only. There is no UI or FFI yet.

| Crate | What it does |
|---|---|
| `grid-fs` | Read-only browsing (Linux, Windows); open a regular file for reading; create-new file, no-replace rename, remove own temporary; safe single-file copy |
| `grid-hash` | Streaming SHA-256 with bounded memory, cancellation, progress, structured report; incremental `Hasher` |
| `grid-journal` | SQLite with versioned, checksummed migrations; operation journal with crash detection (`interrupted`/`abandon`). Uses `rusqlite` (bundled SQLite) |

Design documents: `Milestone-002-Windows-Provider-Design.md`, `Milestone-004-Copy-Design.md`, `Milestone-005-Journal-Design.md` (the last has **not** been reviewed or approved).

## 2. Validation on Windows 11 (2026-12-08)

`cargo test --workspace`: 8 parser, 13 copy (1 large-file test is ignored), 14 provider native, 7 hash, 1 hash-through-provider, 12 journal unit, 2 journal crash/reopen (1 child-process helper is ignored).
`cargo test --release -p grid-fs --test copy -- --ignored` (1 GiB copy): pass.
`cargo fmt --check` and `cargo clippy --workspace --all-targets -- -D warnings`: clean on the
Windows target. On `x86_64-unknown-linux-gnu` it is clean for every crate except `grid-journal`, which cannot be cross-built here (its bundled SQLite needs a Linux C compiler).

Not run: Developer Mode OFF/ON matrix from the old handoff, OneDrive, FAT/exFAT, SMB, long
paths, removable media. The symlink test ran under the current Developer Mode setting only.

## 3. Bugs found by running on Windows

1. `ReOpenFile` is denied on directory handles, so every listing failed with `PermissionDenied`.
   Fixed (`b570e43`): reopen through `NtCreateFile` relative to the held handle.
2. `SetFileInformationByHandle` rejects a `RootDirectory` in a rename. Fixed (`f8fa0ef`):
   `NtSetInformationFile` with `FileRenameInformationEx`.

## 4. Not verified

- **`grid-journal` on Linux:** never compiled. **Linux runtime:** every Linux test, including `open_file`, `RENAME_NOREPLACE` and the permission
  tests, has only been compiled. Run `cargo test --workspace` on a Linux machine before claiming
  Linux support.
- Cloud (OneDrive) listing: the cloud path of `reopen` has no test.
- A write error part-way through a copy; access revoked part-way through; measured peak memory.
- `SourceChanged` cannot see a same-size, same-timestamp rewrite.

## 5. Known limitations

- A crash during a copy leaves a `.grid-copy-*.part` file. Nothing removes it automatically: the
  journal's `interrupted()` points at the directory, `find_temporaries` lists the leftovers, and
  the caller removes them.
- Copy does not write to the journal by itself; no caller wires them together yet.
- A temporary left by a dead copy is recognised by name only.
- Copy preserves content and modified time only (no permissions, ACLs, streams or hard links).
- Same OS only; no batch, move or trash.

## 6. Environment on this machine

Rust 1.100.1 (`stable-x86_64-pc-windows-msvc`), Visual Studio Build Tools 2022 (C++, which also compiles bundled SQLite), target
`x86_64-unknown-linux-gnu` added for cross-checks. Git has no identity configured; commits so far
reuse the author of the earlier commits via `-c user.name`/`user.email`.

## 7. Next

Review Milestone-005 decisions J1-J8, then wire copy to the journal in a caller, add the file
index tables the journal's missing foreign keys point to, and run everything on Linux.