# ADR-0004: Local Database

| Field | Value |
|---|---|
| ADR ID | ADR-0004 |
| Title | Local Database |
| Product | GRID File Manager |
| Status | Proposed |
| Date | 2026-11-14 |
| Decision owners | Product Owner and Technical Lead |
| Related ADRs | ADR-0002 Rust Shared Core; ADR-0005 File Provider Abstraction; ADR-0006 Indexing Strategy; ADR-0008 Crypto Strategy |
| Related documents | Product Blueprint; MVP-Scope.md; SRS.md; Technical Architecture; Database Design; Security Architecture; Platform-Support-Matrix.md; AGENTS.md |

> **Status note:** This ADR records the recommended local persistence strategy. It becomes an accepted project decision only after schema, concurrency, crash-recovery, packaging, and platform tests are completed. `Proposed` decisions must not be silently treated as production-validated.

---

## 1. Context

GRID File Manager needs local persistence for application-owned metadata and state, including:

- user-created tags;
- workspaces and Project Bundle references;
- operation journal entries;
- metadata about locations and provider references that the user has authorized;
- local index state and indexed file metadata;
- scan progress and reconciliation state;
- application-level preferences that belong in structured persistence.

The local database is part of the offline-first product. Core local functionality must not depend on a GRID account, network connection, remote database, or GRID Private Cloud.

The database will contain more than disposable cache data. Some records are user-created organizational metadata that should survive application restarts and upgrades. Other records—such as observations gathered by indexing—can be rebuilt from the filesystem/provider when access is available. Treating both groups as equally disposable would risk losing user work; treating both as permanently authoritative would make recovery and reconciliation unnecessarily difficult.

The application runs on four different operating-system families. A local persistence solution should be embedded, portable, easy to package, and usable from the Rust Shared Core. It must also behave predictably under application crashes, device restarts, low storage, and concurrent reads/writes.

The cloud architecture is separate. The future GRID Private Cloud may use PostgreSQL or another server database, but the cloud database is not a remote replacement for the local database and must not be required for local use.

## 2. Decision drivers

1. Local-first and offline operation.
2. Reliability and transactional integrity for user-created metadata.
3. Small operational footprint and straightforward cross-platform packaging.
4. Compatibility with Rust Shared Core and native application hosts.
5. Safe access from concurrent UI, indexing, and file-operation workflows.
6. Crash recovery and controlled schema migration.
7. Clear separation of durable metadata and rebuildable index data.
8. Data privacy and minimization of sensitive information.
9. Support for large metadata collections without loading everything into memory.
10. Recoverability without making unsupported universal recovery claims.
11. Ability to test migrations and integrity on all target platforms.
12. No coupling to GRID Private Cloud.

## 3. Options considered

### Option A — SQLite embedded database

**Advantages**
- Embedded database with no separate database server to install or operate.
- Transactional SQL storage suitable for structured local metadata.
- Available across the target operating systems.
- Supports indexes, constraints, transactions, and concurrency suitable for a single-device application.
- Backup and integrity facilities are available in SQLite.
- Fits local-first operation and can be packaged with the application or provided by the platform where appropriate.

**Disadvantages**
- SQLite permits only one writer at a time, so write concurrency must be designed deliberately.
- WAL mode has filesystem and same-host limitations.
- Schema migrations and application upgrades remain the responsibility of GRID.
- Database encryption is not provided by the standard SQLite database format itself.
- Large content blobs and high-volume write workloads need careful design.

**Assessment:** Selected as the recommended local database.

### Option B — Separate local database server

Examples include PostgreSQL or MariaDB running locally.

**Advantages**
- Familiar server database features and administration tools.
- Strong multi-client and server-oriented concurrency model.
- Potentially closer to a future cloud database environment.

**Disadvantages**
- Requires a server process, lifecycle management, installation, upgrades, ports, credentials, and operational recovery.
- Increases application footprint and attack surface.
- Adds complexity on Android and sandboxed applications.
- Unnecessary for the initial local metadata workload.
- Could make a simple local operation depend on a service being available.

**Assessment:** Rejected for local MVP persistence. PostgreSQL remains a candidate for the future cloud service under a separate architecture decision.

### Option C — Flat files / JSON documents

**Advantages**
- Human-readable and easy to inspect.
- No SQL engine dependency for simple settings.
- Useful for small configuration files and portable exports.

**Disadvantages**
- Relationships, concurrent updates, filtering, and transactional changes become harder to maintain.
- Multi-record updates can leave inconsistent state without a careful transaction protocol.
- Large indexed metadata collections become inefficient.
- Migrations and integrity constraints must be implemented manually.

**Assessment:** Not selected as the primary local metadata store. Small human-readable configuration or export files may still be used for appropriate non-authoritative purposes.

### Option D — Multiple specialized local databases

For example, one database for user metadata, another for indexing, and another for search.

**Advantages**
- Different workloads can use different tuning and retention policies.
- Rebuildable data can be isolated from durable user metadata.
- Some maintenance tasks may become easier to scope.

**Disadvantages**
- Cross-database operations and migrations become more complicated.
- More files, connection lifecycles, backup coordination, and recovery states are introduced.
- The MVP has not yet demonstrated a workload that requires this separation.
- A failed or partial update across databases can create inconsistent references.

**Assessment:** Not selected for the initial MVP. Logical separation within one database is preferred. Physical database separation may be reconsidered from benchmark evidence.

## 4. Decision

GRID File Manager will use **SQLite as the embedded local database for application-owned structured metadata**.

The default topology will be:

- one local database per application profile on a device/OS user account;
- stored in the operating system's designated private application-data location;
- accessed through the Rust persistence layer where shared behavior is appropriate;
- not shared as a live database file across devices;
- not placed in a network filesystem or user-selected sync folder;
- independent from any cloud database or GRID account.

The initial MVP will use **one SQLite database per local profile**, with logical separation between durable application metadata and rebuildable index state. Separate physical databases are deferred until there is measured evidence that they are necessary.

### 4.1 Platform storage location

The native application is responsible for obtaining the correct application-private data directory:

| Platform | Storage location direction |
|---|---|
| Windows | Per-user application data location intended for local application state |
| Linux | XDG-compliant per-user application data/state location, selected consistently by the application |
| Android | App-private internal storage; do not put the database in shared user storage |
| macOS | Application Support or another appropriate app-private container location |

The actual directory names and migration policy must be documented in the platform implementation. Do not hard-code one platform's path convention into shared domain logic.

The database must not be stored:
- beside arbitrary user files;
- inside a user-selected folder being indexed;
- on a network filesystem;
- in a cloud-synced directory;
- in a removable location by default;
- in a world-readable or otherwise broadly accessible directory.

SQLite WAL relies on same-host shared-memory behavior and is not designed for a database shared over a network filesystem. This is one reason the live local database must remain on a supported local filesystem. See the SQLite WAL documentation in References.

### 4.2 Local database ownership

The Rust persistence layer is the recommended owner of local schema, repositories, migrations, and transaction boundaries.

Native applications own:
- choosing the platform-appropriate private data directory;
- obtaining any required platform storage access;
- application lifecycle and shutdown coordination;
- secure key/credential storage if a future design requires it;
- user-facing import/export/backup workflows.

The Rust Shared Core must not assume it can choose arbitrary OS paths or bypass the native application's sandbox.

### 4.3 Candidate Rust database access library

The PoC should evaluate `rusqlite` first as the candidate Rust SQLite binding because it provides a direct embedded SQLite interface without requiring GRID to expose an async runtime across the FFI boundary.

This is an implementation candidate, not a binding-library decision frozen by this ADR. The team must validate:
- supported target triples and native build configuration;
- bundled versus platform SQLite linkage;
- SQLite feature availability;
- licensing and dependency maintenance;
- behavior under concurrent access;
- migration and backup API ergonomics;
- binary size and packaging.

The team may choose another maintained Rust SQLite binding if evidence shows a materially better fit. The choice must be recorded in implementation documentation or a follow-up ADR if it changes the architecture.

## 5. Database contents and data classification

The database must distinguish user-owned data from derived observations.

### 5.1 Durable GRID metadata

Examples:
- tags and tag assignments;
- workspace definitions;
- Project Bundle membership/reference records;
- user-controlled preferences that require relational consistency;
- durable operation journal records, subject to retention policy;
- user-defined exclusions or indexing configuration.

These records represent user intent or GRID application history. They must not be discarded as though they were a disposable index cache.

### 5.2 Rebuildable or reconcilable data

Examples:
- observed file metadata collected from selected locations;
- index rows and search acceleration structures;
- duplicate scan candidates;
- directory scan checkpoints;
- watcher cursors and provider observation state;
- derived aggregates such as storage summaries.

These records may become stale when files change outside GRID, permissions are revoked, a provider becomes unavailable, or watcher events are missed. They must carry enough state to be reconciled or rebuilt.

The filesystem/provider remains the source of truth for current file existence and file content. The local index is an observation/cache, not proof that a file still exists or remains accessible.

### 5.3 Data that must not be stored as ordinary database fields

Do not store:
- full user file contents for ordinary indexing;
- passwords, access tokens, or cloud credentials;
- raw encryption keys or key-encryption keys;
- private signing keys;
- arbitrary clipboard contents;
- unnecessary sensitive file contents in logs;
- unrestricted copies of file data merely to support previews.

Preview artifacts or thumbnails, if implemented later, should have explicit cache lifecycle and storage policy. The database should ordinarily store references and metadata, not large binary payloads.

### 5.4 Sensitive metadata

File names, paths, URI references, tags, workspace names, and operation history can reveal personal or organizational information.

Therefore:
- database files must be protected by OS-level application/user permissions and sandbox controls;
- logs must avoid unnecessary path/name disclosure;
- diagnostic export must require explicit user action and explain what is included;
- deletion/export behavior must distinguish database metadata from the original files;
- future encryption-at-rest requirements must be addressed by ADR-0008 and a separate implementation/security review.

Standard SQLite database files are not automatically encrypted. Do not describe the local database as encrypted merely because the device may have full-disk encryption.

## 6. Journal mode, durability, and connection policy

### 6.1 WAL mode

The recommended initial journal mode is **Write-Ahead Logging (WAL)**, subject to validation on the actual target filesystems.

Reasons:
- readers can generally proceed while a writer is active;
- writes append to the WAL before checkpointing into the main database;
- it is suitable for a local application with UI reads and background metadata updates.

Important limitations:
- there is still only one writer at a time;
- all processes using the WAL database must be on the same host;
- WAL must not be used as a way to share the live database over a network filesystem;
- long-running readers can delay checkpoints and allow the WAL file to grow;
- backup and copy procedures must account for the WAL and shared-memory sidecar files.

The application must monitor database size and checkpoint behavior. It must not manually delete `-wal` or `-shm` files while the database may be open.

### 6.2 Synchronous policy

The initial recommendation is `synchronous=FULL` with WAL for the primary local database because tags, workspaces, and durable GRID metadata represent user work and should prioritize commit durability.

SQLite documents that `FULL` in WAL mode adds a sync at each transaction commit and provides ACID durability across power loss, while `NORMAL` in WAL mode remains consistent but may lose a recently committed transaction following power loss or system crash. See SQLite PRAGMA documentation in References.

This recommendation has a performance cost. The PoC must benchmark:
- tag/workspace interactive writes;
- journal writes;
- bulk index ingestion;
- large metadata batches;
- application responsiveness under sustained indexing.

If performance requires a different durability policy for rebuildable index workloads, that must be designed explicitly. Do not silently weaken durability for user-created metadata. A future implementation may separate connections or databases by data class only after concurrency and consistency are tested.

### 6.3 Concurrency

SQLite permits only one writer at a time. GRID must therefore serialize write transactions rather than assume parallel writers will scale.

Initial policy:
- short write transactions;
- no file I/O, network I/O, UI calls, or expensive parsing while holding a database write transaction;
- bounded busy timeout;
- explicit handling of busy/locked results;
- use batch transactions for bulk index ingestion;
- keep read transactions short;
- avoid unbounded queues of pending database writes.

The PoC should compare a single serialized writer/repository executor with a simpler synchronized connection arrangement. The selected mechanism must document thread ownership and shutdown behavior.

A database connection or transaction must not be shared across FFI boundaries. The native app calls domain operations; the Rust persistence layer owns connection management.

### 6.4 Database file location and network filesystems

The database is a local application resource. Users must not be offered an MVP setting that relocates the live database to an arbitrary network share or cloud-synced folder.

A future portable-profile feature would need a separate design covering locking, filesystem semantics, WAL compatibility, backup, and concurrent access. It is outside this ADR's current decision.

## 7. Schema and migration policy

### 7.1 Schema ownership

- The Rust persistence layer owns the authoritative local schema.
- Native UI modules must not issue ad hoc SQL against the application database.
- Database entities must map to domain/repository contracts.
- Provider-specific identifiers and access grants must be modeled without assuming all platforms use paths.
- Rebuildable index tables must be identifiable and separable from durable user metadata at the logical level.

### 7.2 Migration strategy

Use ordered, versioned migrations.

Each migration must:
- have a unique monotonically ordered version;
- have a stable identifier and checksum or equivalent integrity record;
- be applied in a controlled transaction where SQLite permits;
- fail closed with a clear recovery path;
- have tests from a fresh database and from representative previous versions;
- document whether it is additive, data-transforming, or destructive;
- avoid network access and cloud dependency.

Maintain a schema version using SQLite's supported version metadata and/or an application migration ledger. The exact implementation may use `PRAGMA user_version`, a migration table, or both, but it must have one authoritative versioning rule.

Do not silently edit an already released migration. Add a new migration.

### 7.3 Startup and migration flow

Recommended startup flow:

1. Resolve the application-private data directory through the platform adapter.
2. Verify that the directory is available and has appropriate access.
3. Open the database with approved connection settings.
4. Validate database identity and schema version.
5. Run pending migrations under a migration lock/transaction policy.
6. Run lightweight integrity/availability checks appropriate for startup.
7. Initialize repositories and expose the database to application services.
8. If a migration fails, preserve the original database and present a recoverable error; do not delete or replace it automatically.

Avoid expensive full database integrity checks on every ordinary launch. Use a combination of normal SQLite error handling, targeted startup checks, and scheduled/diagnostic integrity checks.

### 7.4 Destructive migrations

A migration that drops, rewrites, or irreversibly transforms user-created metadata requires:
- a documented data transformation;
- a tested backup/snapshot path;
- tests with realistic data volumes and edge cases;
- explicit rollback/recovery strategy;
- review and approval.

A coding agent must not create a destructive migration without calling out its impact in the change summary.

## 8. Index lifecycle and consistency

The local database is not the authority for current filesystem state.

Requirements:
- index records include provider-aware references and observation state;
- a record can be stale, inaccessible, missing, or pending reconciliation;
- permission revocation must not be interpreted as proof that the file was deleted;
- watcher events are hints and must be reconciled with provider enumeration;
- scan checkpoints must not imply a completed scan if the process was interrupted;
- indexing can be paused, excluded, rebuilt, or reconciled;
- user-created tags/workspaces should remain intact when an index is rebuilt;
- deleting an index record must not delete the underlying file or user-created workspace silently.

Detailed index algorithm, event handling, query structure, and indexing tables are owned by ADR-0006.

## 9. Backup, export, restore, and corruption handling

### 9.1 Consistent backup

Do not copy only the main `.db` file while a WAL database is open and assume it is a valid standalone snapshot.

Use an SQLite-consistent backup mechanism, such as the SQLite Online Backup API or another documented supported snapshot method. The Online Backup API can produce a consistent destination snapshot while allowing the source database to remain in use for much of the backup process. See SQLite Backup API documentation in References.

An alternative offline procedure may close all connections and safely checkpoint before copying, but this must be implemented and tested as a coordinated shutdown procedure.

Backup/export scope must clearly state whether it includes:
- durable GRID metadata;
- indexing state;
- cached previews/thumbnails;
- preferences;
- operation journal history.

The default should prioritize durable GRID metadata. Rebuildable index data may be omitted or offered as an optional export component.

### 9.2 Restore

Restore must:
- validate the backup format and schema version;
- run integrity validation before activation;
- never overwrite the active database while it is open;
- preserve the pre-restore database until the restored copy has passed checks;
- report any metadata that cannot be restored;
- avoid changing or replacing original user files.

### 9.3 Corruption or I/O failure

If SQLite reports corruption or persistent I/O failure:
- stop writes to the affected database;
- preserve the original database and associated diagnostic evidence;
- do not delete WAL/SHM sidecars manually;
- attempt supported integrity/backup recovery procedures on a copy;
- distinguish recoverable index loss from loss of durable GRID metadata;
- ask for explicit user consent before replacing the active database;
- if a fresh database is created, report that tags/workspaces/journal history may be missing;
- never claim that all user data can always be recovered.

Index tables may be rebuilt from accessible filesystem locations. User-created tags and workspaces may not be reconstructable without a valid backup.

### 9.4 Backup feature scope

This ADR defines database safety requirements. It does not promise a general-purpose file backup product, cloud backup, universal undelete, or complete recovery of user file contents.

A user-facing metadata backup/export workflow may be introduced in a later MVP increment after its UX and retention policy are specified.

## 10. Security and privacy

- Use the platform's application-private data directory and least-privilege access.
- Do not store credentials, tokens, raw keys, or key-encryption keys in ordinary SQLite tables.
- Do not assume the database file is encrypted.
- Use parameterized SQL statements; never concatenate untrusted values into SQL.
- Validate identifiers and query scope before executing repository methods.
- Treat file names, paths, provider metadata, and imported database files as untrusted input.
- Do not expose SQL errors containing sensitive paths or data directly to end users.
- Diagnostic exports require explicit consent and must avoid secrets.
- Database migrations are trusted code and must be reviewed like application code.
- Use foreign keys and integrity constraints where appropriate.
- Do not attach untrusted databases or execute untrusted SQL from imported files.
- Any future SQLCipher or other encryption layer requires ADR-0008 alignment, key lifecycle design, platform testing, and a separate security review.

## 11. Performance and resource considerations

- Use pagination or bounded result sets for large listings.
- Never load every indexed file row into memory to render a directory view.
- Use batch transactions for bulk indexing.
- Keep transactions short.
- Avoid large BLOB storage for ordinary file metadata.
- Add indexes based on measured query plans and actual access patterns.
- Measure database growth and WAL growth under realistic scans.
- Handle low disk space gracefully; failed metadata writes must not be reported as successful.
- Run `ANALYZE`, `VACUUM`, or checkpoint maintenance only under a documented policy; do not run expensive maintenance on every launch.
- Tune page cache, mmap, checkpoint thresholds, and cache sizes only from benchmark evidence.

Search implementation, including FTS5 or other indexing strategies, is deferred to ADR-0006.

## 12. Consequences

### 12.1 Positive consequences

- Local functionality has a self-contained persistence layer.
- No local database server needs to be installed or managed.
- User-created GRID metadata has transactional storage.
- Index state can be reconciled or rebuilt without destroying workspaces and tags.
- The database can be tested independently from the UI.
- Cloud persistence remains a separate architecture concern.

### 12.2 Negative consequences and trade-offs

- Write transactions must be serialized.
- WAL and checkpoint management add operational details.
- Schema evolution requires disciplined migrations.
- A local database can still be lost through device failure or user deletion unless a valid backup exists.
- The standard SQLite file is not automatically encrypted.
- Multi-process access, network storage, and portable database profiles are intentionally constrained.
- Performance tuning must balance durability with high-volume indexing.

These trade-offs are accepted provisionally for the MVP.

## 13. Validation plan

### 13.1 PoC

The local database PoC must demonstrate:

1. Create a fresh database in the native application's private data directory.
2. Apply versioned schema migrations.
3. Insert and retrieve tags, workspaces, and provider-aware references.
4. Ingest a batch of rebuildable file metadata.
5. Perform concurrent reads while serialized writes are in progress.
6. Exercise lock/busy handling and bounded retry behavior.
7. Simulate process termination during a transaction and verify recovery behavior.
8. Simulate low disk space or a write failure and verify that the UI is not told the write succeeded.
9. Create a consistent backup while the database is active.
10. Restore a backup to a separate database and validate it.
11. Rebuild index data without deleting tags or workspaces.
12. Run integrity checks and migration tests on Windows, Linux, Android, and macOS targets.

### 13.2 Required test cases

- Fresh database creation.
- Upgrade from every supported schema version.
- Migration interrupted before commit.
- Database locked by another connection/process.
- Concurrent reader and writer.
- Long-running read transaction and checkpoint behavior.
- WAL growth and checkpoint completion.
- Application crash during a write.
- OS/device restart simulation where the test environment allows.
- Disk full and read-only filesystem.
- Database moved, missing, or inaccessible.
- Corrupt database copy.
- Missing or stale provider reference.
- Backup during active writes.
- Restore with incompatible schema version.
- Unicode metadata and unusually long names within documented limits.
- Large index table and pagination.
- Android process death and app restart.
- macOS/Windows sandbox and private-directory permission checks.

### 13.3 Acceptance criteria

This ADR may move to `Accepted` when:
- SQLite works on each target platform and packaged build;
- private application storage is used correctly;
- WAL behavior is validated on supported local filesystems;
- write serialization and busy handling are demonstrated;
- durability policy is benchmarked and approved;
- migrations pass upgrade and interruption tests;
- durable metadata and rebuildable index data are clearly separated;
- backup/restore uses a consistent database snapshot;
- corruption handling preserves the original database and avoids silent data loss;
- the Product Owner and Technical Lead approve the final persistence contract.

## 14. Implementation rules for coding agents

While this ADR is `Proposed`:

- Treat SQLite as the recommended local database for PoC.
- Do not introduce a local database server for MVP without a new ADR.
- Do not put the live database in a network or cloud-synced folder.
- Do not copy only the main DB file while WAL may be active.
- Do not delete `-wal` or `-shm` sidecars manually.
- Do not store passwords, tokens, or raw encryption keys in SQLite.
- Do not store full user file contents for ordinary indexing.
- Do not mix durable user metadata with disposable cache semantics.
- Do not choose FTS/search implementation before ADR-0006.
- Do not create destructive migrations without backup and review.
- Do not claim database encryption or universal recovery without implementation evidence.
- Do not change the ADR status automatically.

After acceptance:
- Keep schema ownership in the Rust persistence layer.
- Require migration and test coverage for every schema change.
- Keep database transactions short.
- Preserve durable metadata during index rebuilds.
- Document database storage, backup, and recovery behavior for each platform.

## 15. Revisit conditions

Revisit this ADR if:
- measured workload exceeds SQLite's practical limits;
- multiple independent local processes need sustained concurrent writes;
- a platform's sandbox or packaging model prevents the proposed storage approach;
- the product requires a portable shared database profile;
- local encryption becomes a committed MVP requirement;
- the index workload requires physical separation from durable metadata;
- a different embedded database demonstrates materially better reliability and lifecycle cost.

Any change must be recorded in a new ADR that supersedes this one. Do not silently rewrite the original decision.

## 16. References

- SQLite Write-Ahead Logging: https://www.sqlite.org/wal.html
- SQLite PRAGMA documentation (`synchronous`, integrity and connection settings): https://www.sqlite.org/pragma.html
- SQLite Online Backup API: https://www.sqlite.org/backup.html
- SQLite FTS5 documentation (for future search evaluation): https://www.sqlite.org/fts5.html
- ADR-0002: Rust Shared Core.
- ADR-0005: File Provider Abstraction.
- ADR-0006: Indexing Strategy.
- ADR-0008: Crypto Strategy.
- `MVP-Scope.md`.
- `database-design.md`.
- `Security-Architecture.md`.
- `AGENTS.md`.

---

## Approval

| Role | Name | Decision | Date |
|---|---|---|---|
| Product Owner | TBD | Pending | TBD |
| Technical Lead | TBD | Pending | TBD |
| Rust/Core Engineering Review | TBD | Pending | TBD |
| Database / Persistence Review | TBD | Pending | TBD |
| Platform Engineering Review | TBD | Pending | TBD |
