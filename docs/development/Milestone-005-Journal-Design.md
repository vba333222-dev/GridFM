# Milestone 005: Local Database and Operation Journal

| Field | Value |
|---|---|
| Status | Implemented; verified on Windows 11 only. **Not reviewed or approved as a design** |
| Scope | SQLite open and migrations, and the operation journal. No file index, tags, workspaces, FFI or UI |
| Related | ADR-0004 (`Proposed`), `database-design.md`, FR-FILE-007 |

The decisions below were taken by the implementer and need Product Owner review.

## 1. Decisions

| ID | Decision | Why |
|---|---|---|
| J1 | New crate `grid-journal`, using `rusqlite` 0.40 with the `bundled` feature | ADR-0004 names `rusqlite` as the first candidate. Bundled SQLite avoids depending on a system library, which Windows lacks. Licences: rusqlite and libsqlite3-sys MIT; SQLite is public domain. Cost: a C compiler is needed to build, so Linux needs one. |
| J2 | `schema_migrations` (version, name, SHA-256 checksum, time) is the only schema-version authority; `PRAGMA user_version` is not used | ADR-0004 7.2 requires one rule. Checksums detect an edited shipped migration. |
| J3 | Opening fails closed: a database newer than the build, or with an altered migration, is reported and left untouched | ADR-0004 7.3 step 8. |
| J4 | Each migration runs in one `BEGIN IMMEDIATE` transaction | Two processes cannot both apply it; a failure rolls the whole step back. |
| J5 | WAL and `synchronous=FULL`; `foreign_keys=ON`; 5 s busy timeout. A filesystem that refuses WAL makes `open` fail | ADR-0004 6.1, 6.2. |
| J6 | The journal records starts durably before work begins; `interrupted()` lists `running` operations and `abandon()` closes them | A crash leaves `running` rows, which is the only signal that work was cut short. |
| J7 | `interrupted()` is read-only; `abandon()` is a separate call made after cleanup | If the program crashes during cleanup, the record is not lost. |
| J8 | The journal never touches files. Recovery for copy: the item's `destination` is the destination directory; `grid_fs::copy::find_temporaries` lists `.grid-copy-*.part` there; the caller removes them with `Directory::remove_file` | Keeps the journal free of filesystem code and leaves deletion to the caller. |

## 2. Deviations from `database-design.md`

- `operation_items.source_file_entry_id` and `destination_provider_id` are omitted: the tables
  they reference do not exist yet. A later migration must add them.
- `operation_logs.id` and `operation_items.id` are 128-bit random hex from SQLite's
  `randomblob`, not UUIDs.
- A partial index `ix_operation_running` is added for the recovery query.

## 3. Privacy

The journal stores operation type, initiator, status, times, byte counts, error codes, and two
caller-supplied opaque strings (`destination`, `recovery_metadata`). A destination directory is
sensitive metadata under ADR-0004 5.4. The database is **not encrypted**. `Error` carries no
paths, names or SQL parameters. No file contents are stored.

## 4. Tested on Windows 11

Migrations: fresh, repeated, upgrade from a previous version with data kept, changed migration
rejected, newer database rejected and untouched, failing migration rolled back. Journal:
end-to-end record, distinct ids and UTC times, no double finish, states that are not outcomes
refused, foreign key enforced, `interrupted`/`abandon` semantics. Crash: a child process starts a
copy record, leaves a temporary, and is killed with `abort`; a new process finds the record, finds
and removes the temporary, and abandons the operation.

## 5. Not done or not verified

- **Linux:** `grid-journal` was not compiled for Linux (the C build needs a Linux toolchain,
  unavailable on this machine). Run the workspace tests on Linux.
- The copy operation does not write to the journal by itself. A caller must call `begin`,
  `add_item`, `complete_item` and `finish` around `copy_file`. No such caller exists yet.
- WAL on network or removable filesystems, concurrent writers from two processes, power loss
  during commit, database growth and retention, and backup are untested.
- A temporary left by a dead copy is recognised by name only. If a copy is genuinely running in
  the same directory, listing it and removing it would break that copy; the caller must rule
  that out.
- Only the `Copy` operation type exists. No undo state beyond the constant `not_available`.
- `summary_json` is always `{}`.
