# GRID File Manager — Testing Strategy

**Document:** `Testing-Strategy.md`  
**Product:** GRID File Manager  
**Version:** 1.0  
**Status:** Proposed quality and verification baseline  
**Prepared:** 14 November 2026  
**Related documents:** `blueprint.md`, `architecture.md`, `SRS.md`, `database-design.md`, `API-Specification.md`, `OpenAPI.yaml`, `Security-Architecture.md`, `Development-Roadmap.md`

---

## 1. Purpose

Dokumen ini menetapkan strategi pengujian GRID File Manager untuk:
- Rust Shared Core;
- aplikasi native Windows, Linux, Android, dan macOS;
- local database, indexing, dan filesystem operations;
- preview, parser, archive, dan processing modules;
- automation, vault, and P2P features;
- Cloud REST API, PostgreSQL, object storage, sync, dan GRID Instant Share;
- installer, update, packaging, dan release process.

Tujuannya bukan hanya memastikan fitur berjalan pada happy path, melainkan membuktikan bahwa aplikasi tetap aman dan dapat dipulihkan ketika permission dicabut, file berubah, disk penuh, aplikasi crash, jaringan terputus, tenant tidak berwenang, atau input sengaja dimanipulasi.

## 2. Testing principles

1. **Requirement-driven:** setiap test case menaut ke SRS requirement atau security control.
2. **Risk-based:** operasi file, encryption, tenant isolation, parser, sync, dan update mendapat prioritas pengujian lebih tinggi.
3. **Test early:** PoC dan test harness dibuat sebelum implementasi penuh.
4. **Deterministic where possible:** test tidak bergantung pada waktu, jaringan publik, atau data pengguna nyata.
5. **Real OS validation:** filesystem dan permission behavior harus diuji pada OS nyata, bukan hanya unit test.
6. **Non-destructive fixtures:** test tidak pernah menggunakan file pengguna atau direktori produksi.
7. **Fault injection:** uji disk-full, network loss, permission revocation, crash, stale cursor, dan duplicate requests.
8. **Security is quality:** authorization, data isolation, privacy, dan supply-chain tests adalah release gate.
9. **No false parity:** fitur diuji berdasarkan kemampuan OS/provider, bukan asumsi semua platform identik.
10. **No AI in initial release:** tidak ada test untuk AI endpoints atau embedding pipeline pada initial scope.

## 3. Test objectives

| ID | Objective | Evidence |
|---|---|---|
| TO-001 | Verify functional correctness against SRS | Requirement-to-test traceability |
| TO-002 | Protect original files and user metadata | File integrity and no-side-effect tests |
| TO-003 | Verify local-first/offline behavior | No-account/no-network test runs |
| TO-004 | Verify cross-platform compatibility | OS/device/filesystem matrix |
| TO-005 | Verify safe handling of untrusted files | Fuzz, sandbox, resource-limit evidence |
| TO-006 | Verify authentication and authorization | API security test suite |
| TO-007 | Prove tenant isolation | Cross-tenant negative test report |
| TO-008 | Verify sync integrity and conflict handling | Offline/replay/crash test report |
| TO-009 | Verify performance and resource bounds | Benchmark and stress results |
| TO-010 | Verify recovery and update safety | Migration, restore, signature test evidence |

## 4. Test levels and test pyramid

```text
                 +------------------------+
                 | Release / Acceptance   |
                 | End-to-end, real OS    |
                 +------------------------+
               +----------------------------+
               | Security / Compatibility  |
               | Pen test, device, upgrade  |
               +----------------------------+
             +--------------------------------+
             | Integration / Contract         |
             | DB, API, FFI, providers, sync   |
             +--------------------------------+
           +------------------------------------+
           | Component / Property / Fuzz        |
           | Parsers, state machines, filesystem|
           +------------------------------------+
         +----------------------------------------+
         | Unit Tests                              |
         | Domain logic, validation, transformations|
         +----------------------------------------+
```

### 4.1 Unit tests

Test isolated logic without relying on external services:
- domain model validation;
- path/name normalization functions;
- file operation state transitions;
- hash calculation and streaming boundaries;
- duplicate candidate grouping;
- metadata sanitization logic;
- rule condition evaluation;
- sync state machine;
- cursor and idempotency key validation;
- quota arithmetic and size calculations;
- error mapping;
- cryptographic wrapper behavior around vetted libraries.

### 4.2 Component tests

Test modules with controlled dependencies:
- Rust Shared Core components;
- SQLite repositories and migrations;
- FFI memory ownership and callback lifecycle;
- parser/preview helper process;
- archive extraction engine;
- automation runner;
- object storage adapter using a local emulator or test bucket;
- KMS abstraction using a test key service.

### 4.3 Integration tests

Test real boundaries:
- Shared Core ↔ Windows P/Invoke;
- Shared Core ↔ Android JNI;
- Shared Core ↔ macOS C ABI;
- GTK/GIO ↔ filesystem;
- platform adapter ↔ OS permissions;
- SQLite ↔ index and operation journal;
- API ↔ PostgreSQL/RLS;
- API ↔ object storage;
- API ↔ queue and worker;
- sync engine ↔ API and file provider.

### 4.4 End-to-end tests

Verify user workflows through actual application UI and service endpoints:
- browse/inspect/hash/copy;
- batch rename and conflict resolution;
- indexing/search/rebuild;
- exact duplicate review and move-to-trash;
- workspace reference/relink;
- upload/download;
- offline sync and conflict resolution;
- share create/redeem/revoke;
- device revoke and reauthentication.

### 4.5 Manual exploratory testing

Use for usability, unusual OS behavior, accessibility, and workflows difficult to automate. Manual exploration supplements, not replaces, repeatable automated tests.

## 5. Test environments

### 5.1 Environments

| Environment | Purpose | Data policy |
|---|---|---|
| Developer local | Fast unit/component tests | Synthetic fixtures only |
| CI | Deterministic build/test and static checks | Synthetic fixtures only |
| Integration | Real services in ephemeral or isolated test environment | Synthetic fixtures |
| Staging | Release-candidate validation | Synthetic or approved masked data |
| Production | Monitoring and smoke verification | Real customer data; no destructive test |

Never run destructive integration tests against production storage or customer tenants.

### 5.2 Environment parity

- Use the same major DB engine and relevant configuration across staging and production.
- Use the same object-storage behavior and signed URL policies where possible.
- Mirror API gateway rate limits and request size constraints.
- Keep OS, runtime, and packaging versions aligned with supported release targets.
- Store test secrets in a dedicated secret manager.
- Do not reuse production credentials in CI or staging.
- Make environment selection explicit in test tooling.

## 6. Platform and compatibility matrix

### 6.1 Platform validation

| Platform | Native stack | Primary integration tests |
|---|---|---|
| Windows | C# / WinUI 3 | P/Invoke, ACL, UAC, file locks, Recycle Bin, Shell, signed installer |
| Linux | Rust / GTK4 / GIO | GIO, portals, keyring, D-Bus, Flatpak permissions, GNOME/KDE |
| Android | Kotlin / Compose | JNI, SAF, persisted URI grants, lifecycle, WorkManager, Keystore |
| macOS | SwiftUI/AppKit | C ABI, security-scoped bookmarks, sandbox entitlements, Keychain, FSEvents |

### 6.2 Filesystem matrix

Test only filesystems officially declared as supported, but include representative cases:
- NTFS;
- ext4;
- Btrfs if supported;
- APFS;
- removable FAT/exFAT where supported;
- SMB/SFTP/WebDAV provider behavior when those connectors are released;
- Android document providers with differing capabilities.

Important variations:
- case-sensitive vs case-insensitive names;
- Unicode normalization;
- maximum component/path length;
- symbolic links and reparse points;
- hardlinks where applicable;
- timestamps and precision;
- file locking and sharing modes;
- atomic rename support;
- removable drive disconnection;
- network latency and reconnect behavior;
- filesystem full or quota exceeded.

A platform/provider combination must be declared unsupported rather than silently assumed if reliable safe behavior cannot be established.

### 6.3 Minimum device coverage

For every release candidate:
- at least one clean-install device/environment per supported platform;
- one upgrade-from-previous-version environment per platform;
- one low-resource or minimum-spec device where relevant;
- Android physical device coverage, not emulator only;
- Linux test across the declared desktop environments;
- Windows standard-user account and restricted-permission test;
- macOS sandboxed/notarized build test.

Exact OS versions and device list must be maintained in a release compatibility matrix.

## 7. Test data and fixture management

### 7.1 Controlled file corpus

Maintain synthetic fixtures covering:
- zero-byte, tiny, medium, and large files;
- Unicode, whitespace, long, reserved, and special-character names;
- case-only name differences;
- identical files with different names;
- same filename with different content;
- near-duplicate images;
- files modified during hash/index/transfer;
- truncated/corrupted files;
- nested/deep directory structures;
- symbolic links and path loops;
- read-only and permission-denied files;
- locked/open files;
- archives with traversal, symlink entries, nested archives, high compression ratio;
- supported and unsupported PDF/Office/image/audio/video/3D samples;
- huge CSV/log/Parquet test datasets generated synthetically;
- sync manifests with duplicate, stale, missing, and conflicting items.

### 7.2 Data governance

- No real customer file in automated tests.
- No personal data in shared fixture repositories.
- Document test fixture origin and license for format samples.
- Scan fixtures for malware and unintended secrets.
- Keep intentionally malicious fixtures in restricted security-test locations.
- Store expected hashes for integrity checks.
- Regenerate synthetic data deterministically where possible.

## 8. Functional test suites

### 8.1 Application shell and navigation

Test:
- app startup/shutdown and crash recovery;
- navigation across allowed locations;
- tabs and dual-pane behavior on desktop;
- keyboard navigation;
- view mode persistence;
- loading, empty, permission-denied, offline, and failure states;
- unsupported capability presentation;
- accessibility labels and focus management.

### 8.2 File operations

Test:
- create/open/copy/move/rename/delete;
- multi-select and batch operations;
- conflict policies: fail, skip, keep-both, replace only where explicitly supported;
- progress and cancellation;
- partial completion;
- file locked or in use;
- insufficient disk space;
- permission changes during operation;
- target changes after preview;
- removable device disconnect;
- duplicate destination name;
- cross-volume move behavior;
- recycle-bin/trash fallback;
- no silent overwrite;
- operation journal accuracy;
- undo/recovery path and partial recovery reporting.

Critical assertion: hash/source metadata of originals must remain unchanged for operations that are supposed to be read-only or create derived output.

### 8.3 File inspector, hash, and duplicates

Test:
- metadata fields by provider;
- unknown/missing timestamps;
- MIME/extension mismatch;
- SHA-256 streaming against known test vectors;
- cancellation mid-hash;
- file changes while hashing;
- stale fingerprint invalidation;
- duplicate candidates with same size but different bytes;
- identical content across separate providers;
- hash collision handling policy (do not infer equality solely from filename/size);
- duplicate grouping never deletes files automatically.

### 8.4 Indexing and search

Test:
- selected scope only;
- recursive/non-recursive scope;
- exclusion patterns;
- pause/resume;
- scan interruption and resume;
- watcher event coalescing/loss;
- full reconciliation;
- permission revocation;
- file rename/move/delete after indexing;
- stale provider references;
- index rebuild;
- FTS availability/fallback;
- large dataset pagination;
- no cloud upload of local index by default.

### 8.5 Tags and workspaces

Test:
- create/rename/delete tag;
- many-to-many tag assignment;
- workspace creation with no file copy/move;
- adding/removing references;
- source file move/deletion/offline;
- workspace broken-reference state;
- relinking to correct object;
- duplicate reference handling;
- note/checklist persistence;
- workspace deletion does not delete source files.

### 8.6 Automation and expiration

Before P1 release:
- dry-run makes no file changes;
- action scope cannot escape selected root;
- rules do not execute arbitrary shell/script;
- loops/repeated events are bounded;
- disabled rule does not execute;
- permission revocation stops or blocks action;
- sync/upload action cannot bypass explicit consent;
- per-item result and run history are accurate;
- expiration reminder/grace period works;
- quarantine/trash behavior is recoverable;
- permanent deletion is explicit and logged.

### 8.7 Preview and processing

Test:
- unsupported file fallback;
- malformed content;
- large dimensions and file size;
- parser timeout and memory limit;
- no script/macro execution;
- no network fetch from remote templates or embedded objects;
- archive path traversal and decompression bomb defenses;
- source file unchanged after annotation/conversion;
- PDF page rendering and navigation;
- streaming CSV/log without loading full file;
- parser helper crash does not crash the main application;
- cache privacy and cache clearing;
- preview behavior for vault-locked content.

## 9. Local database testing

### 9.1 Schema and migration

- Fresh install creates expected schema.
- Every migration upgrades previous supported schema.
- Migration checksum detects unexpected modification.
- Interrupted migration recovers safely.
- Failed migration does not silently discard user-authored tags/workspaces/notes.
- Foreign key enforcement is enabled per connection.
- Unique constraints and partial indexes behave as expected.
- Schema rollback/forward recovery is documented.

### 9.2 Integrity and recovery

Test:
- SQLite integrity check;
- WAL and backup behavior;
- app crash during write transaction;
- disk full during migration/write;
- read-only database or directory;
- database file inaccessible;
- database corruption;
- index rebuild from filesystem;
- workspace reference recovery after index row loss;
- no deletion of source files when database rows are deleted.

### 9.3 Concurrency

- simultaneous read and write;
- indexing while file operations occur;
- background hash and UI metadata query;
- DB busy/locked behavior;
- bounded retry and timeout;
- connection close during task;
- process termination during WAL checkpoint.

## 10. Shared Core and FFI testing

### 10.1 Rust core

- unit tests for domain logic and state machines;
- property-based tests for path normalization and sync transitions;
- fuzz tests for parsers and untrusted protocol structures;
- error mapping and panic boundaries;
- cancellation and progress semantics;
- resource limits and bounded buffers;
- thread-safety and lifecycle.

### 10.2 FFI boundary

For C#, Kotlin, and Swift:
- ABI version compatibility;
- struct layout and alignment;
- UTF-8 and non-ASCII filename handling;
- buffer ownership and release;
- repeated create/destroy cycles;
- callback lifetime;
- cancellation race;
- native exception/panic containment;
- thread affinity;
- null/invalid handle handling;
- out-of-memory and partial initialization;
- long-running task shutdown.

Use sanitizers and memory tools where available. No Rust panic may unwind across a C ABI boundary.

### 10.3 JNI-specific tests

- JNI reference lifetime and local/global reference management;
- app process death during native work;
- thread attachment/detachment;
- Android lifecycle changes;
- URI grant revoked while native task is running;
- large buffer and memory pressure;
- error propagation to Kotlin.

## 11. API and cloud contract testing

### 11.1 OpenAPI validation

Every pull request affecting API contracts must:
- parse `OpenAPI.yaml`;
- lint style and semantic rules;
- resolve all local `$ref` references;
- detect breaking changes;
- validate example payloads;
- generate/compile representative clients;
- run contract tests against implementation.

OpenAPI is the single source of truth for public Cloud REST API after approval.

### 11.2 API functional tests

Test:
- authentication, expired/revoked tokens;
- tenant membership and role checks;
- required and optional field validation;
- pagination cursor scope;
- If-Match/ETag concurrency;
- idempotency key reuse and payload mismatch;
- status/error code consistency;
- request size and rate limit;
- unknown response field compatibility;
- API version compatibility;
- device registration and revocation.

### 11.3 Upload/download tests

- multipart part authorization;
- expired signed URL;
- unauthorized object ID;
- part replay or duplicate receipt;
- completion called twice;
- missing/reordered parts;
- bad ETag/checksum;
- final content hash mismatch;
- concurrent quota reservation;
- incomplete upload cleanup;
- interrupted transfer and resume;
- signed URL never appears in logs;
- downloaded file not marked complete before integrity validation.

### 11.4 Cloud metadata and lifecycle tests

- folder parent must be same tenant;
- node cannot be its own parent or create cycles;
- name conflict behavior;
- move across folders;
- trash/tombstone/restore;
- version retention;
- permanent purge permission;
- share and version relationships;
- audit records are immutable to application roles;
- usage metering idempotency.

## 12. Tenant isolation and cloud security testing

This is a mandatory pre-cloud-beta and pre-GA test suite.

### 12.1 Two-tenant fixture

Create synthetic:
- Tenant A with users A1/A2 and devices A-D1/A-D2;
- Tenant B with users B1/B2 and devices B-D1/B-D2;
- unique files, folders, versions, shares, thumbnails, sync roots, quotas, and backups per tenant.

Use distinct content hashes and recognizable test markers. Never use actual customer data.

### 12.2 Cross-tenant negative tests

Attempt Tenant A to:
1. list Tenant B root;
2. read or mutate Tenant B node by ID;
3. create child under Tenant B folder;
4. request Tenant B object version/download grant;
5. read Tenant B thumbnail/preview;
6. search for Tenant B metadata;
7. use Tenant B sync cursor/session;
8. submit Tenant B manifest or sync operation;
9. read/revoke Tenant B share;
10. access Tenant B usage/quota/audit records;
11. restore Tenant B backup;
12. influence worker job with forged Tenant B context.

Expected: request denied or resource existence consistently concealed. No content, count, metadata, timing oracle, signed URL, or cache object should leak beyond the approved disclosure policy.

### 12.3 RLS and connection pool tests

- Use exact runtime DB role, not table owner.
- Confirm no `BYPASSRLS`.
- Confirm missing tenant context returns no tenant data.
- Switch tenant context between requests on the same pooled connection.
- Simulate exception/rollback before returning connection to pool.
- Ensure transaction-local tenant context is cleared automatically.
- Verify background workers cannot inherit a stale tenant setting.
- Test admin/migration role separately and audit its use.

### 12.4 Object storage, cache, and worker tests

- Attempt bucket prefix listing from client.
- Guess object key and request direct object.
- Reuse signed URL after expiry.
- Reuse URL with changed method/object.
- Test CDN/cache key isolation.
- Test thumbnail key collision.
- Test temporary file cleanup after worker crash.
- Forge queue payload tenant ID.
- Retry worker job across tenant boundary.
- Restore tenant backup into wrong namespace.

### 12.5 Release rule

Any confirmed cross-tenant data disclosure or unauthorized modification is a release blocker. Do not waive a tenant isolation issue as a low-priority UI bug.

## 13. Authentication, authorization, and session tests

Test:
- OAuth PKCE state/nonce and redirect URI validation;
- invalid issuer/audience/signature;
- expired access token;
- refresh token rotation/reuse detection;
- refresh token stored only in secure platform store;
- logout;
- session revocation;
- device revocation while client is online;
- revocation while client is offline followed by reconnect;
- tenant membership revoked during an active session;
- role downgrade;
- unauthorized support/admin access;
- public share redemption without account;
- share redemption does not create tenant membership.

## 14. Cryptography and vault testing

### 14.1 Cryptographic implementation

- use known-answer test vectors for vetted algorithms;
- verify correct authentication failure on modified ciphertext;
- verify ciphertext tamper, truncation, reordering, and wrong-AAD rejection;
- verify nonce uniqueness strategy at scale;
- test key wrapping/unwrapping and rotation;
- test corrupted/missing key reference;
- test key revocation and recovery paths;
- ensure key material is not logged or serialized into ordinary DB;
- test random number generation through platform-supported CSPRNG.

Do not write tests that merely confirm encrypt/decrypt round-trip; include tamper and misuse cases.

### 14.2 Vault lifecycle

- create/open/lock/unlock;
- wrong password and rate limiting where relevant;
- recovery-key workflow;
- app crash during write;
- device reboot;
- auto-lock and manual lock;
- stale plaintext preview cache;
- temporary file cleanup;
- vault metadata confidentiality;
- restore/backup behavior;
- loss of recovery material and user-facing warning;
- ensure lock does not claim guaranteed secure memory erasure.

A cryptographic algorithm or file format change requires migration and backwards-compatibility tests.

## 15. Parser, archive, and plugin security testing

### 15.1 Fuzzing

Fuzz:
- file format detection;
- path and filename normalization;
- archive directory entries;
- nested archive metadata;
- image metadata/EXIF/XMP;
- PDF structure;
- document property extraction;
- sync request payloads;
- JSON deserialization;
- FFI boundary input.

### 15.2 Resource exhaustion

Test:
- zip bombs and high compression ratios;
- huge dimensions and decompression;
- deeply nested documents/archives;
- excessive page/frame/object count;
- large CSV records;
- malformed Unicode/metadata;
- parser infinite loops/timeouts;
- memory and CPU cap enforcement.

### 15.3 Plugin tests (when implemented)

- manifest schema validation;
- signature/tampered package rejection;
- permission prompt and revocation;
- filesystem path escape;
- unauthorized network request;
- process sandbox escape attempts;
- CPU/memory/time limits;
- extension disable/uninstall;
- API version mismatch;
- plugin cannot read vault keys or cloud refresh tokens.

Plugin marketplace is not a launch requirement for MVP.

## 16. Synchronization testing

### 16.1 State machine

Test all supported state transitions:
- local-only to queued/uploading/current;
- cloud-only to queued/downloading/current;
- local and cloud both changed;
- delete/tombstone/restore;
- conflict resolution;
- paused/revoked sync root;
- expired session and cursor;
- quota exceeded;
- device revoked.

### 16.2 Failure scenarios

- network loss before request;
- network loss after server commit but before client response;
- duplicate request due to retry;
- client crash before applying change;
- client crash after applying change but before cursor commit;
- stale cursor;
- expired sync session;
- local file changed during upload;
- cloud file changed during download;
- same file renamed independently on two devices;
- file deleted offline and changed online;
- device clock skew;
- duplicate manifest item;
- provider permission revoked mid-sync;
- low disk space during download;
- remote version purged while client is offline.

### 16.3 Required properties

- sync operation is idempotent or has an explicit duplicate/replay outcome;
- client cursor advances only after successfully applying received changes;
- no silent last-write-wins for conflicting content;
- conflict retains both sides until resolution/retention;
- downloaded content is integrity-checked;
- local paths are scoped to selected sync root;
- no file outside sync root is uploaded;
- revoked devices cannot continue cloud sync after server enforcement;
- user can pause/remove sync root without deleting cloud files.

## 17. P2P and sharing tests

### 17.1 Local P2P

- pairing code expiry;
- unauthorized peer;
- replayed pairing code;
- wrong device identity;
- LAN attacker;
- peer disconnect/reconnect;
- transfer interruption;
- checksum mismatch;
- session key/nonce misuse;
- interface binding and firewall behavior;
- transfer only selected files;
- revoke/expire pairing;
- no open server listener when transfer is inactive.

### 17.2 Public shares

- high-entropy token generation;
- token hashing and one-time disclosure;
- token not in query strings/logs/referrers;
- password verification;
- expiry;
- revocation;
- max download count under concurrency;
- rate limiting;
- redemption handle scope and expiry;
- redemption cannot access another node or tenant;
- share metadata API never returns raw token;
- no cache after share expires/revokes.

## 18. Performance, scalability, and resource testing

### 18.1 Local performance scenarios

Use repeatable synthetic datasets:
- 10k, 100k, and 1M index entries;
- shallow high-fan-out and deep nested folders;
- many small files and a small number of huge files;
- large hash queues;
- concurrent indexing and file operations;
- thumbnails/previews for many images;
- large CSV/log streaming.

Measure:
- startup time;
- folder navigation latency;
- filename search;
- metadata filtering;
- index throughput;
- SHA-256 throughput;
- batch operation throughput;
- memory peak and steady-state;
- CPU, disk I/O, and battery on Android;
- local DB and cache growth.

### 18.2 Cloud load scenarios

Test:
- many small files;
- large multipart uploads;
- concurrent uploads per tenant;
- large folder listings/pagination;
- sync catch-up after long offline period;
- burst share downloads;
- quota checks under concurrent upload;
- background job spikes;
- uneven tenant size distribution;
- audit/change feed growth.

Measure:
- API p50/p95/p99 latency;
- request error rate;
- DB connection pool saturation;
- row lock/deadlock rate;
- object storage throughput;
- egress/relay consumption;
- worker queue latency;
- tenant-level resource fairness;
- cost per tenant and per GB transferred.

Numeric SLOs must be established after PoC benchmarks and service cost modeling. Do not claim performance targets without recorded environment and dataset.

### 18.3 Soak tests

Run sustained indexing, sync, preview, and cloud transfer workloads long enough to reveal:
- memory leaks;
- handle/file descriptor leaks;
- queue growth;
- database bloat;
- watcher degradation;
- cache growth;
- token/session refresh failures;
- resource fairness problems.

## 19. Reliability, recovery, and fault injection

Inject:
- process kill during copy/move/index/hash;
- device sleep/resume;
- battery low and background task suspension;
- removable drive disconnect;
- network timeout, DNS failure, TLS failure;
- database lock and disk full;
- object storage failure;
- queue unavailable;
- stale worker lease;
- corrupted local database;
- migration interruption;
- crash during upload completion;
- crash during restore;
- backup restore from older snapshot.

Expected results:
- operation not reported completed falsely;
- original files remain safe;
- partial results are reported;
- retry does not duplicate data or usage;
- index can reconcile;
- sync cursor is not advanced prematurely;
- service recovers without cross-tenant contamination.

## 20. Accessibility and UX testing

Test:
- keyboard navigation on desktop;
- screen reader labels and announcements;
- focus order and focus restoration;
- high contrast/system theme behavior;
- text scaling and localization-safe layouts;
- touch target size on Android;
- progress and cancellation accessibility;
- destructive confirmation clarity;
- permission prompts and explanation;
- empty/offline/error/conflict states;
- no color-only status signaling;
- discoverability of sync and upload state.

Accessibility validation is part of product acceptance, not an optional visual polish stage.

## 21. Test automation and CI strategy

### 21.1 Pull request pipeline

```text
Pull Request
    |
    +--> Format / Lint / Type Check
    |
    +--> Unit Tests
    |
    +--> Static Analysis / Secret Scan
    |
    +--> Dependency and License Scan
    |
    +--> DB Migration and Schema Tests
    |
    +--> OpenAPI Lint / Ref / Breaking-Change Check
    |
    +--> Component and Contract Tests
    |
    +--> Build Native Artifacts
    |
    +--> Smoke Tests
    |
    +--> Upload Test Results / SBOM
```

### 21.2 Nightly pipeline

- full integration tests;
- cross-platform UI smoke tests;
- filesystem/permission matrix;
- parser fuzz regression corpus;
- sync and network fault injection;
- database migration matrix;
- cloud tenant-isolation regression;
- performance benchmark subset;
- dependency advisory scan.

### 21.3 Release candidate pipeline

- full supported platform matrix;
- upgrade/install/uninstall tests;
- signing/notarization verification;
- full regression suite;
- independent security tests as phase requires;
- performance and soak tests;
- backup/restore validation for cloud;
- release artifact provenance and SBOM;
- manual acceptance sign-off.

### 21.4 CI security controls

- CI secrets stored in secret manager;
- untrusted pull requests do not receive production secrets;
- build runners are isolated and disposable where practical;
- artifact retention is controlled;
- signing credentials separated from ordinary test jobs;
- branch protections and required review;
- pin action/plugin dependencies where applicable;
- logs are scanned for secrets.

## 22. Test tooling strategy

Tool choices should be confirmed against the actual stack and team capabilities. Example categories:

| Area | Candidate tools / approach | Notes |
|---|---|---|
| Rust unit/integration | `cargo test`, `cargo fmt`, `clippy` | Baseline Rust quality |
| Rust fuzzing | `cargo-fuzz` / libFuzzer | Focus on parsers, path, serialization |
| Rust sanitizers | Sanitizer-enabled builds where supported | Validate unsafe/FFI paths |
| C# | `dotnet test`, analyzers | Windows integration |
| Kotlin/Android | Gradle test, Android instrumentation | JNI, SAF, lifecycle |
| Swift/macOS | XCTest, Swift compiler diagnostics | C ABI, sandbox, Keychain |
| UI automation | Platform-native UI test frameworks | Use per-OS tools |
| API contract | OpenAPI parser/linter and schema test tools | OpenAPI is source of truth |
| API integration | HTTP test client and ephemeral service stack | AuthZ and lifecycle |
| PostgreSQL | Migration tests, RLS tests, transaction tests | Test with production-like roles |
| Object storage | Local emulator plus real staging bucket | Signed URL behavior differs by provider |
| Security scanning | SAST, secret scan, SCA, container scan | Tool names selected by CI owner |
| Load testing | HTTP load generator and workload scripts | Avoid production customer endpoints |
| Observability | Metrics/log/tracing test assertions | Verify no sensitive data leaks |

Do not introduce tools solely because they are listed here. Select maintained tools with clear licensing, supported runners, and measurable value.

## 23. Coverage, quality metrics, and defect policy

### 23.1 Coverage

Coverage is a diagnostic, not proof of correctness.

Proposed targets after initial baseline:
- high-risk domain/state-machine logic: strong branch coverage target agreed by engineering;
- critical authorization and tenant isolation: every allow/deny matrix cell exercised;
- file mutation workflows: all operation states and relevant failure branches tested;
- parser/crypto wrappers: explicit negative/tamper/fuzz cases in addition to unit coverage;
- FFI: all public ABI functions and ownership/error paths tested.

Do not accept a release based only on a global code coverage percentage.

### 23.2 Defect severity

| Severity | Meaning | Release handling |
|---|---|---|
| Blocker | Data loss, cross-tenant leak, key compromise, unsafe destructive behavior, broad crash | Block release |
| Critical | Severe security/function failure with high user impact | Block release |
| High | Major feature failure or significant security issue | Fix before release or formally approved exception |
| Medium | Limited impact with workaround | Track and prioritize |
| Low | Cosmetic/minor issue | Backlog |

Security findings follow the stricter policy in `Security-Architecture.md`.

### 23.3 Quality indicators

Track:
- escaped defect rate;
- crash-free sessions;
- file operation failure/partial rate;
- index reconciliation error rate;
- stale fingerprint rate;
- sync conflict and retry rates;
- upload/download integrity failure;
- API p95/p99 and error rates;
- tenant authorization denial anomalies;
- restore success rate;
- installer/update verification failure;
- accessibility defects by release.

Thresholds must be set after baseline measurement.

## 24. Test traceability

Every SRS requirement must link to at least one verification method.

Example mapping:

| Requirement group | Test suite |
|---|---|
| FR-SHELL | UI navigation, keyboard, accessibility, platform smoke |
| FR-FILE | File operations, conflict, cancellation, TOCTOU, recovery |
| FR-INFO | Metadata, hashing, fingerprint invalidation |
| FR-SEARCH | Indexing, FTS, filters, duplicates, large-file scan |
| FR-WS | Workspace references, broken refs, relink, no source mutation |
| FR-AUTO | Dry-run, scope, loop prevention, execution history |
| FR-PREV | Parser fuzz, sandbox, archive safety, resource limits |
| FR-SEC | Vault crypto, key lifecycle, metadata sanitization |
| FR-CONN | P2P pairing, provider capability, interruption |
| FR-CLOUD | AuthZ, tenant isolation, upload/download, sync, shares |
| FR-CONTEXT | Timeline event source, Folder X-Ray completeness |
| FR-EXT | Manifest, signatures, sandbox and permission model |
| NFR-PERF | Benchmarks, memory/CPU, load, soak |
| NFR-REL | Fault injection, crash/restart, backup/restore |
| NFR-SEC | Security regression, SAST/SCA, penetration |
| NFR-PRIV | Offline/no-account, no silent upload, telemetry inspection |

Maintain a traceability file or test management view with:
- SRS requirement ID;
- test case ID;
- test level;
- platform/provider;
- automation status;
- latest result/build;
- evidence link;
- defect reference;
- acceptance owner.

## 25. Release acceptance criteria

### 25.1 Local MVP

- all mandatory P0 acceptance criteria pass;
- offline/no-account local workflows pass;
- file mutation and recovery tests pass;
- index rebuild and DB migration tests pass;
- supported platform matrix passes;
- preview/archive security limits pass;
- critical/high security issues are resolved or approved under policy;
- signed installers/updates verify;
- user documentation and known limitations are published.

### 25.2 P1 feature release

- feature-specific functional tests pass;
- no source file is modified unexpectedly;
- permission scope and destructive behavior are validated;
- new DB migrations pass upgrade/recovery;
- parser/process/resource limits are tested where applicable;
- privacy and telemetry review is complete.

### 25.3 GRID Private Cloud beta

- authentication and server-side authorization pass;
- tenant isolation tests cover database, object storage, cache, search, queue, backup/restore and support paths;
- upload/download integrity passes;
- quota and abuse protection pass;
- sync crash/replay/conflict suites pass;
- share expiry/revocation tests pass;
- audit and incident workflows are operational.

### 25.4 GRID Private Cloud GA

- independent penetration test completed;
- cross-tenant isolation assessment passed;
- tenant-scoped restore rehearsal passed;
- RPO/RTO and backup retention validated;
- key management and privileged access reviewed;
- service monitoring and incident response ready;
- no unresolved critical or unapproved high-severity findings;
- privacy, retention, terms, and user-facing cloud security disclosures approved.

## 26. Test reporting

A test report for each release candidate should include:
- build identifier, commit, and artifact hashes;
- OS, device, runtime, and filesystem details;
- test suite and test data version;
- pass/fail/blocked/skipped counts;
- known flaky tests and rationale;
- defect list by severity;
- security scan and SBOM summary;
- performance benchmark comparison;
- migration/backup/restore evidence;
- tenant isolation evidence for cloud release;
- release recommendation and approvers.

Do not mark a test passed if it was skipped or run against a materially different environment without documenting the deviation.

## 27. Open testing decisions

1. Exact supported OS versions and physical test device fleet.
2. Minimum/recommended hardware profiles.
3. Numeric performance SLOs after PoC.
4. CI provider and secure runner configuration.
5. UI automation framework per platform.
6. Selected fuzzing and sanitizing tools.
7. Supported filesystem/provider matrix for each release.
8. Supported preview format corpus and licensing.
9. Test data retention and artifact access policy.
10. Cloud load targets, tenant count assumptions, file-size distribution, and egress profile.
11. Independent penetration test scope and timing.
12. Accessibility standard and formal conformance target for each platform.
13. Defect severity/exception approval authority.
14. Required test evidence retention period.

## 28. Definition of test readiness

Testing is ready to support implementation when:
- each P0 requirement has a test case or an explicit planned verification method;
- local and cloud test environments are isolated;
- synthetic test corpus is versioned and licensed;
- test runners exist for all target native platforms;
- CI gates for lint, unit, build, secret scan, SCA, and OpenAPI validation are active;
- test reporting and defect severity are standardized;
- tenant-isolation test fixtures and authorization matrix are ready before cloud development;
- fault-injection approach is defined for file operations and sync;
- release acceptance owners are assigned.

---

## Appendix A — Starter test-case ID convention

Suggested convention:

```text
TC-<DOMAIN>-<NNNN>

Examples:
TC-FILE-0001   Copy file within one local provider
TC-FILE-0002   Permission revoked during copy
TC-INDEX-0001  Rebuild local index
TC-WS-0001     Workspace reference survives file index refresh
TC-API-0001    Reject expired access token
TC-TENANT-0001 Deny cross-tenant node read
TC-SYNC-0001   Resume upload after network interruption
TC-VAULT-0001  Reject modified ciphertext
TC-PARSER-0001 Reject archive path traversal
TC-UPDATE-0001 Reject tampered installer/update
```

## Appendix B — Non-negotiable test invariants

- Never use real customer content in automated test fixtures.
- Never run destructive tests against production.
- A denied permission must not become an implicit elevated-access fallback.
- Source files must remain unchanged for read-only inspection, hash, and preview.
- File references and index records must be revalidated before destructive operations.
- Duplicate detection never triggers automatic deletion.
- Workspace deletion never deletes source files.
- Local P0 workflows pass with cloud unavailable.
- Tenant A cannot access any protected Tenant B resource or derivative.
- A sync cursor advances only after changes are applied.
- An upload is not marked complete until integrity verification succeeds.
- A public share token cannot grant tenant membership or broader resource access.
- Preview and archive handlers never execute active content.
- A release is not accepted solely from code coverage or happy-path tests.
