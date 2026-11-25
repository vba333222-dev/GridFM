# GRID File Manager — Technical Architecture

**Document:** `architecture.md`  
**Product:** GRID File Manager  
**Version:** 1.0  
**Status:** Proposed architecture baseline  
**Related document:** `blueprint.md`  
**Last updated:** 14 November 2026

---

## 1. Purpose and scope

Dokumen ini menerjemahkan Product Blueprint GRID File Manager menjadi rancangan teknis tingkat tinggi yang dapat digunakan sebagai dasar proof of concept (PoC), SRS teknis, pemilihan library, dan implementasi bertahap.

GRID File Manager adalah sistem manajemen file lintas platform dengan aplikasi native untuk Windows, Linux, Android, dan macOS. Produk harus tetap berguna untuk operasi file lokal tanpa akun, koneksi internet, atau layanan cloud.

Dokumen ini mencakup:

- arsitektur aplikasi native per sistem operasi;
- shared core dan batas integrasi antarbahasa;
- modul dan tanggung jawabnya;
- penyimpanan lokal, indeks, dan metadata;
- sinkronisasi dan konektivitas;
- GRID Private Cloud dan isolasi tenant;
- keamanan, privasi, dan model ancaman;
- distribusi, deployment, observability, pengujian, dan tahapan implementasi.

Dokumen ini **bukan** spesifikasi implementasi final. Pilihan library, versi runtime, protokol, skema database, dan ukuran infrastruktur harus divalidasi melalui PoC serta pengujian pada perangkat target.

## 2. Architectural principles

1. **Native-first:** setiap platform menggunakan UI dan API sistem operasi yang sesuai.
2. **Local-first:** operasi file lokal tidak bergantung pada backend atau koneksi internet.
3. **Offline-first:** fitur yang dapat dijalankan lokal tetap tersedia saat offline.
4. **Privacy by design:** pemrosesan lokal menjadi pilihan default; upload/sync hanya dilakukan atas tindakan dan konfigurasi pengguna.
5. **Safe by default:** operasi destruktif memerlukan preview, konfirmasi, undo/quarantine jika memungkinkan, dan audit lokal.
6. **Modular:** fitur, provider storage, previewer, dan processor dipisahkan melalui interface yang terdefinisi.
7. **Least privilege:** akses filesystem, jaringan, dan cloud diberikan sesuai kebutuhan minimum.
8. **No AI in initial release:** tidak ada ketergantungan pada LLM, inference cloud, embedding, atau AI API pada rilis awal.
9. **No silent cloud upload:** pengguna memilih lokasi dan konten yang disinkronkan.
10. **Tenant isolation:** semua akses cloud diperiksa di server, bukan hanya disembunyikan di UI.
11. **Recoverable operations:** indeks dapat dibangun ulang dari sumber file; metadata NEXUS lama tidak menjadi dependency. (Nama produk yang digunakan adalah GRID File Manager.)
12. **Observable and testable:** operasi penting menghasilkan log terstruktur tanpa membocorkan isi file atau rahasia.

## 3. System context

### 3.1 Main components

```text
+---------------------------------------------------------------------+
|                         GRID File Manager                           |
|                                                                     |
|  +------------------+  +------------------+  +-------------------+  |
|  | Windows Native   |  | Linux Native     |  | macOS Native      |  |
|  | C# / WinUI 3     |  | Rust / GTK4      |  | Swift / SwiftUI   |  |
|  | Win32 / Windows  |  | GLib / GIO       |  | AppKit / File APIs|  |
|  +--------+---------+  +--------+---------+  +---------+---------+  |
|           |                     |                      |            |
|           +---------------------+----------------------+            |
|                                 |                                   |
|                     +-----------v-----------+                       |
|                     | Platform Adapter      |                       |
|                     | filesystem, events,   |                       |
|                     | permissions, preview  |                       |
|                     +-----------+-----------+                       |
|                                 |                                   |
|                     +-----------v-----------+                       |
|                     | GRID Shared Core      |                       |
|                     | Rust libraries        |                       |
|                     | operations, rules,    |                       |
|                     | index, metadata, sync |                       |
|                     +-----------+-----------+                       |
|                                 |                                   |
|                     +-----------v-----------+                       |
|                     | Local Data Layer      |                       |
|                     | SQLite + file cache   |                       |
|                     | operation journal     |                       |
|                     +-----------------------+                       |
+---------------------------------+-----------------------------------+
                                  |
                   Optional authenticated network
                                  |
                +-----------------v------------------+
                |             GRID Services          |
                |                                    |
                | API Gateway / Identity / Tenant    |
                | Sync Coordinator / Share Service   |
                | Metadata DB / Object Storage       |
                | Queue / Audit / Observability      |
                +-----------------+------------------+
                                  |
                +-----------------v------------------+
                |       GRID Private Cloud           |
                | Tenant-scoped namespace, policy,   |
                | quota, encryption, backup, restore |
                +------------------------------------+
```

### 3.2 Trust boundaries

- **Local device boundary:** application process, operating system, local filesystem, local database, and user-controlled encryption keys.
- **Network boundary:** all communication to GRID services or external storage providers is untrusted until authenticated and protected with TLS.
- **Service boundary:** API, identity, sync, metadata, and object storage are separate logical trust zones.
- **Tenant boundary:** every cloud resource belongs to exactly one tenant and is authorized server-side.
- **External provider boundary:** SMB, SFTP, WebDAV, NAS, and third-party cloud providers are treated as external systems with their own credentials and failure modes.

## 4. Platform architecture

The product uses native UI stacks. Shared business logic should be implemented in Rust only where reuse is valuable and stable. Platform-specific behavior remains in native adapters.

| Platform | Native UI / application layer | OS integration | Shared core integration |
|---|---|---|---|
| Windows | C# / WinUI 3 | Win32, Windows.Storage, Shell APIs, file watchers | C ABI via native library or carefully scoped P/Invoke |
| Linux | Rust / GTK4 / Libadwaita | GIO, GLib, D-Bus, portals, inotify/fanotify where appropriate | Direct Rust crate integration |
| Android | Kotlin / Jetpack Compose | Storage Access Framework, MediaStore, WorkManager, Keystore, intents | JNI through a narrow, versioned interface |
| macOS | Swift / SwiftUI + AppKit | FileManager, File Provider APIs where applicable, Keychain, FSEvents | C ABI module or Swift-compatible native interface |

### 4.1 Windows

- Use WinUI 3 for the main native interface.
- Use Windows APIs for shell integration, file operations, permissions, recycle-bin behavior, and filesystem notifications.
- Do not assume every operation can bypass Windows file locks, ACLs, Controlled Folder Access, or antivirus scanning.
- Package using MSIX/MSI/EXE and provide a portable build only if update and permission behavior can be supported safely.

### 4.2 Linux

- GTK4 and Libadwaita provide the primary GNOME-oriented native experience.
- Use GIO for URI-based and virtual filesystem access where possible.
- Test GNOME and KDE environments; do not assume desktop-specific portal, file chooser, notification, or theme behavior is identical.
- Distribute through Flatpak as a strong sandboxed option, with DEB/RPM/AppImage considered according to support cost.
- Filesystem watcher limits and permission differences must be handled gracefully.

### 4.3 Android

- Kotlin and Jetpack Compose provide the native UI.
- Use Storage Access Framework for user-granted access to documents and folders. Do not assume unrestricted access to all shared or private storage.
- Use WorkManager for deferrable background work; Android may delay or stop background tasks.
- Use foreground services only for user-visible work that meets Android policy requirements.
- Use Android Keystore for protected key material.
- APK is suitable for direct distribution; AAB is the Play Store publishing format.
- Desktop-only concepts such as dual-pane tabs, global clipboard monitoring, and floating dropzones must be adapted to Android interaction and platform restrictions.

### 4.4 macOS

- SwiftUI for standard application UI and AppKit for advanced file-management interactions where required.
- Use security-scoped bookmarks and user-granted access for sandbox-compatible filesystem access.
- Use Keychain for credentials and key protection.
- Use FSEvents for change observation, while accounting for coalesced events and dropped-event recovery.
- Package as signed and notarized DMG/PKG or App Store distribution where applicable.

## 5. Shared core architecture

### 5.1 Responsibility

The Rust shared core should contain reusable domain logic, not platform UI or assumptions about unrestricted filesystem access.

Recommended modules:

| Module | Responsibility |
|---|---|
| `grid-domain` | File references, identifiers, tags, workspaces, policies, domain types |
| `grid-fs` | Filesystem abstraction, safe copy/move/delete, atomic operations where supported |
| `grid-index` | Local metadata index, search primitives, index rebuild |
| `grid-hash` | SHA-256 and future supported hash strategies |
| `grid-duplicates` | Exact duplicate grouping and non-destructive review |
| `grid-rules` | Rule evaluation and workflow execution policy |
| `grid-journal` | Operation history, undo metadata, recovery state |
| `grid-preview` | Preview capability registry and format dispatch |
| `grid-archive` | Archive listing and extraction safety |
| `grid-sync` | Sync state machine, manifests, conflict detection |
| `grid-crypto` | Cryptographic primitives and key-wrapping interfaces |
| `grid-connectors` | Storage provider interfaces and protocol adapters |
| `grid-ffi` | Stable C ABI boundary for non-Rust clients |

Modules may initially live in a single Rust workspace/repository. Separate crates are logical boundaries, not a requirement to publish every crate independently.

### 5.2 Interface rules

- Expose a small, versioned C ABI to C# and Swift clients; avoid exposing Rust internal types directly.
- Use opaque handles, explicit ownership rules, length-delimited buffers, and structured error codes.
- Do not pass raw pointers across asynchronous callbacks without a documented lifetime contract.
- JNI calls should be coarse-grained; avoid excessive cross-language calls for per-file or per-row operations.
- Keep platform-specific path and permission semantics out of generic domain types.
- Include capability discovery so the UI can show which features are supported on the current OS and filesystem.

### 5.3 Error model

Every operation should return a structured result containing:

- stable error code;
- user-safe message key;
- diagnostic context with secrets and file contents removed;
- retryability classification;
- partial-completion information;
- recovery or rollback availability.

Never treat a multi-file operation as all-or-nothing unless the underlying implementation can actually guarantee atomicity.

## 6. Local data architecture

### 6.1 Local storage

Recommended initial local persistence:

- **SQLite** for application metadata, workspace references, tags, rules, operation journal, sync state, and index records.
- Files remain in their original locations unless the user explicitly moves or copies them.
- Thumbnails, preview cache, and temporary processing output are stored in an application cache directory and are rebuildable.
- Secrets and encryption keys are stored using the platform credential/key store, not in plaintext SQLite preferences.

SQLite is a proposed baseline. Enable foreign keys, transactions, migrations, integrity checks, and a documented backup/recovery strategy. WAL mode may be used after testing filesystem and backup behavior.

### 6.2 Logical data entities

Initial logical entities:

- `FileEntry`: stable GRID identifier, provider identifier, URI/path reference, size, timestamps, MIME/type hints, and observed metadata.
- `FileFingerprint`: algorithm, digest, file size, computation time, and validation status.
- `Tag` and `FileTag`: user-defined labels and associations.
- `Workspace` and `WorkspaceItem`: project bundles that reference files without copying or moving them.
- `Rule`, `RuleCondition`, and `RuleAction`: automation definitions and permissions.
- `Operation`: operation type, input references, result, timestamp, and undo/recovery metadata.
- `TimelineEvent`: event source and confidence, such as GRID action journal or watcher observation.
- `VersionGroup` and `VersionItem`: candidate relationships between file revisions; grouping must not imply that files are identical.
- `SyncRoot`, `SyncItem`, and `SyncCheckpoint`: selected sync roots and local/cloud state.
- `VaultDescriptor`: vault metadata; key material must not be stored directly in ordinary application tables.

### 6.3 Indexing

- Index only locations the user has granted or selected.
- Treat the filesystem as the source of truth; the local index is a cache that can be rebuilt.
- Use filesystem notifications for incremental updates and periodic reconciliation to recover missed events.
- Provide pause, exclude, and resource-limit controls.
- Do not index file contents by default in the MVP; add format-specific text extraction only after privacy, CPU, and storage impact testing.
- Never upload local index content unless the user explicitly enables a feature that requires it and the data flow is clearly disclosed.

### 6.4 File identity

A path is not a permanent identity. Files can be renamed, moved, replaced, or accessed through virtual providers.

Use a provider-aware reference model:

```text
FileReference
  provider_id
  provider_object_id (nullable)
  canonical_uri_or_path
  volume_or_scope_id (nullable)
  observed_size
  observed_modified_time
  fingerprint (optional)
```

Do not rely on inode/file ID alone across filesystems, network shares, removable media, or cloud providers. Revalidate identity before destructive actions.

## 7. File operations and automation

### 7.1 Safe operation pipeline

All file mutations should pass through a common operation pipeline:

1. Resolve source and destination references.
2. Check user-granted permissions and provider capabilities.
3. Validate conflicts, free space, locks, and policy restrictions.
4. Produce a preview/impact summary for batch or destructive actions.
5. Obtain user confirmation where required.
6. Execute with bounded concurrency and cancellation support.
7. Verify results where feasible.
8. Record operation outcome and recovery metadata.
9. Refresh affected indexes and views.

### 7.2 Destructive operations

- Prefer OS recycle bin/trash or GRID quarantine when available.
- Permanent deletion must be explicit and clearly distinguished from moving to trash.
- Do not promise secure erasure on SSDs, copy-on-write filesystems, cloud storage, or journaled filesystems.
- Undo is best-effort and must clearly report when a full rollback is not possible.
- For batch jobs, report successful, failed, skipped, and partially completed items separately.

### 7.3 Automation engine

Use a constrained trigger-condition-action model.

**Triggers:** file created, file changed, file downloaded into a watched folder, scheduled local scan, or user-invoked action.

**Conditions:** filename pattern, extension, size, metadata, source folder, date range, or other deterministic properties.

**Actions:** rename, move, copy, tag, notify, convert through an installed processor, or request user confirmation.

Safety controls:

- dry-run and preview before activation;
- per-rule folder scope and permission scope;
- execution log and pause/disable controls;
- loop prevention and idempotency keys;
- rate and resource limits;
- no arbitrary shell/script execution by default;
- prevent rules from silently uploading files to cloud.

## 8. Preview and processing architecture

Use a provider/handler registry rather than embedding every decoder into the core.

```text
Preview Request
      |
      v
Format Detection
      |
      v
Capability Registry
      |
      +--> Native OS Preview
      +--> Bundled Decoder
      +--> Sandboxed Helper Process
      +--> Unsupported / Safe Fallback
```

### 8.1 MVP preview

- Text, code, and Markdown preview with syntax highlighting.
- Basic image preview using platform-native or approved decoders.
- Basic archive listing.
- Safe PDF preview only after selecting and validating a maintained PDF rendering library.

### 8.2 Later preview capabilities

- RAW, HEIC, AVIF, JXL, TIFF and professional image metadata.
- Office formats and EPUB.
- CSV/log streaming and virtualized tables.
- GLB/glTF and STL first for 3D preview; additional formats only after feasibility and licensing review.
- PSD and proprietary design formats with explicitly limited support.

### 8.3 Processing isolation

- Treat all files as untrusted input.
- Prefer maintained libraries and sandboxed helper processes for complex parsers/codecs.
- Set limits for file size, dimensions, decompression ratio, memory, CPU time, and recursion depth.
- Do not execute scripts, macros, or embedded content during preview.
- Keep original files unchanged; processing should create a new output unless the user explicitly chooses otherwise.
- Verify codec and library licenses before bundling.

## 9. Security architecture

### 9.1 Local application security

- Use OS-protected credential stores for tokens and key material.
- Use least-privilege filesystem access and platform permission APIs.
- Validate paths and defend against symlink/path traversal and time-of-check/time-of-use races.
- Avoid logging file contents, access tokens, passwords, encryption keys, or sensitive metadata.
- Sign installers and application updates; verify update signatures before installation.
- Protect plugin execution with explicit permissions and process isolation.

### 9.2 Cryptography

Use established, maintained cryptographic libraries. Do not implement primitives manually.

Proposed baseline, subject to security review:

- TLS 1.2 minimum with TLS 1.3 preferred for network traffic; modern cipher suites and certificate validation.
- AES-256-GCM or another reviewed AEAD construction for encrypted data at rest.
- Argon2id for password-derived keys where password-based key derivation is required, with parameters benchmarked for supported devices.
- OS keystore/keychain for wrapping or protecting device-specific key material.
- Cryptographically secure random number generation.

A vault should encrypt file contents and relevant metadata, not merely hide a folder. Recovery-key design, password reset behavior, and data-loss consequences must be explicit.

### 9.3 GRID Private Cloud encryption modes

The product must not make ambiguous claims about end-to-end encryption. Two different service models have different capabilities:

**Managed encryption at rest (proposed baseline for general cloud files):**
- TLS in transit and server-side encryption at rest.
- Keys managed by a dedicated key-management service or cloud KMS.
- Strict tenant authorization, audited privileged access, and documented support access.
- Server-side thumbnailing, indexing, sharing, and recovery may be possible according to policy.

**End-to-end encrypted areas (separate capability, later phase):**
- Encryption and decryption occur on authorized client devices.
- Server stores ciphertext and cannot perform ordinary content indexing or preview generation.
- Key recovery and multi-device onboarding require a deliberate design.
- Do not claim zero-knowledge or E2EE until key flows, metadata leakage, recovery, sharing, and threat model have been independently reviewed.

GRID Vault and cloud E2EE should be treated as separate security designs until their key-management requirements are reconciled.

### 9.4 Threat model

At minimum, assess:

- malicious or compromised local process;
- malicious file/parser exploit;
- stolen or unlocked device;
- credential theft and session hijacking;
- insecure direct object reference (IDOR/BOLA);
- cross-tenant data leakage;
- compromised administrator or support account;
- malicious or compromised plugin;
- sync conflict or replay;
- supply-chain compromise and malicious update;
- denial of service through huge files, archive bombs, or excessive sync requests.

Security review should include abuse cases, dependency scanning, static analysis, secret scanning, software composition analysis, fuzzing of parsers, and penetration testing before public cloud launch.

## 10. GRID Private Cloud architecture

GRID Private Cloud is an optional hosted service. Local file management must continue to work if the service is unavailable.

### 10.1 Logical services

| Service | Responsibility |
|---|---|
| API Gateway | TLS termination, routing, request limits, API versioning |
| Identity Service | Authentication, sessions, MFA options, device registration |
| Tenant & Policy Service | Tenant membership, roles, quotas, policy evaluation |
| Metadata Service | Tenant-scoped file/folder metadata and sync manifests |
| Object Storage | File blobs, versions, multipart upload, retention |
| Sync Coordinator | Change manifests, checkpoints, conflict reporting |
| Share Service | Expiring links, passwords/tokens, limits, revocation |
| Notification Service | Sync and sharing status notifications |
| Audit Service | Security and privileged-action audit events |
| Background Workers | Hashing, cleanup, retention, reconciliation, previews if allowed |

These are logical boundaries. The first release may deploy them as a modular monolith with separate worker processes rather than many microservices. Avoid distributed-system complexity before load and team size justify it.

### 10.2 Tenant isolation

Every tenant-owned record and object must carry a server-controlled `tenant_id`.

Enforcement requirements:

- derive tenant membership from authenticated identity and server-side authorization;
- never trust a client-supplied tenant ID as proof of access;
- scope every database query, object-storage key, cache key, search query, queue message, and background job to the tenant;
- enforce authorization on every read, write, list, download, share, restore, and delete operation;
- use tenant-scoped encryption context where supported;
- prevent tenant identifiers or object IDs from becoming authorization controls by themselves;
- audit privileged support and administrative access;
- isolate backup, restore, export, and retention workflows by tenant;
- rate-limit and quota by tenant and user/device.

Physical storage may be shared for cost efficiency, provided logical authorization and isolation are proven. Dedicated databases, buckets, encryption keys, or storage pools may be offered as an enterprise deployment option.

### 10.3 Object storage layout

Use opaque, non-guessable object identifiers. A conceptual key layout:

```text
/tenant/{internal_tenant_id}/objects/{opaque_object_id}
/tenant/{internal_tenant_id}/versions/{opaque_version_id}
```

The client must not be able to select arbitrary storage paths. The API resolves an authorized object reference to the storage location. Do not expose raw bucket credentials to clients.

### 10.4 Sync model

Recommended initial sync model:

- explicit user-selected sync roots;
- manifest-based synchronization;
- content hashing for integrity and change detection;
- resumable multipart upload/download;
- per-file state machine;
- bounded parallel transfers;
- checkpoints and retry with exponential backoff;
- conflict detection rather than silent last-write-wins for concurrent edits;
- user-visible conflict resolution;
- tombstones for deletions and retention policy for recovery.

Conceptual states:

```text
LOCAL_ONLY
  -> QUEUED_UPLOAD
  -> UPLOADING
  -> CLOUD_CURRENT

CLOUD_ONLY
  -> QUEUED_DOWNLOAD
  -> DOWNLOADING
  -> LOCAL_CURRENT

LOCAL_CHANGED + CLOUD_CHANGED
  -> CONFLICT
  -> USER_RESOLUTION

DELETE_REQUESTED
  -> TOMBSTONED
  -> RETENTION_PERIOD
  -> PURGED (subject to policy)
```

A sync engine must distinguish metadata changes from content changes. A file path rename should not automatically imply that the entire file must be uploaded again if the provider can represent the change safely.

### 10.5 Sharing

GRID Instant Share should support:

- explicit user action to create a share;
- expiry time;
- optional password or recipient restriction;
- download limits and revocation;
- audit events;
- encrypted transport;
- clear distinction between LAN transfer, direct remote transfer, and relay-assisted transfer.

Do not promise that remote peer-to-peer transfer will always avoid a relay. NAT, carrier-grade NAT, firewalls, and network policy can require relay infrastructure. Relay usage must be visible in service cost modeling.

### 10.6 Cloud cost controls

- storage quotas and per-plan limits;
- egress and relay usage monitoring;
- version and trash retention limits;
- lifecycle policies for abandoned uploads and expired shares;
- tenant-level usage dashboards;
- alerting for abnormal growth or abuse;
- backup and restore cost accounting;
- fair-use policy and transparent overage behavior.

## 11. API and communication design

### 11.1 API style

Use HTTPS JSON APIs for control-plane operations initially. Use signed, short-lived upload/download authorization or scoped multipart sessions for object transfer. Avoid routing large file bodies through the main application API if direct object storage transfer is available.

Potential API groups:

```text
/v1/auth/*
/v1/devices/*
/v1/tenants/*
/v1/files/*
/v1/folders/*
/v1/sync/*
/v1/shares/*
/v1/quotas/*
/v1/audit/*
```

These are conceptual route groups, not a finalized public contract.

### 11.2 API requirements

- versioned endpoints and backward compatibility policy;
- idempotency keys for mutation requests;
- pagination for list endpoints;
- request size and rate limits;
- consistent error envelope;
- correlation/request IDs;
- authorization and tenant checks at service boundaries;
- no long-lived storage credentials in client apps;
- OpenAPI contract and generated client tests.

### 11.3 Realtime updates

Start with polling or platform-appropriate push notifications for non-critical status. Add WebSocket or server-sent events only where the user experience and scale justify persistent connections. Notifications are hints; clients must reconcile with the authoritative sync manifest.

## 12. External storage connectors

Connectors should implement a common provider interface, but provider capabilities differ.

Initial provider abstraction:

```text
StorageProvider
  list()
  stat()
  read()
  write()
  move()
  copy()
  delete()
  watch()            // optional capability
  create_share()     // optional capability
  get_capabilities()
```

Potential connector order:

1. Local filesystem and removable media.
2. User-granted Android document providers.
3. SMB and SFTP.
4. WebDAV and NAS.
5. Third-party cloud providers through official APIs.

A capability matrix must determine whether each provider supports atomic rename, versioning, server-side copy, watcher events, trash, resumable transfer, and stable object IDs. Do not expose unsupported behavior as if it were universal.

## 13. Plugin and extension architecture

The extension system is a later-stage capability, not an MVP dependency.

Potential extension types:

- preview handlers;
- file processors;
- storage connectors;
- workflow actions;
- metadata extractors;
- integrations.

Security requirements:

- signed package or verifiable publisher identity;
- manifest with version and declared permissions;
- explicit user approval for filesystem and network access;
- process isolation or sandboxing;
- resource limits and timeout;
- revocation/disable/uninstall;
- compatibility API version;
- no unrestricted code execution inside the privileged core process.

Do not ship a plugin marketplace until the permission and review model is operational.

## 14. Deployment and distribution

### 14.1 Desktop and mobile clients

| Platform | Initial package targets | Important release controls |
|---|---|---|
| Windows | MSIX and/or MSI/EXE | Code signing, update signature validation |
| Linux | Flatpak first; DEB/RPM based on demand | Repository signing, sandbox permissions |
| Android | AAB for Play Store; APK for controlled distribution | App signing, scoped permissions, Play policy |
| macOS | Signed/notarized DMG or PKG | Developer ID, notarization, hardened runtime |

### 14.2 Cloud environments

Start with a modular deployment:

- stateless API application;
- relational metadata database;
- object storage;
- background worker;
- queue or job broker where needed;
- KMS/secrets manager;
- centralized logs, metrics, and alerts;
- automated backup and tested restore process.

Keep development, staging, and production environments separate. Production customer data must not be copied into development or staging without an approved anonymization and access process.

### 14.3 Backup and disaster recovery

- encrypt backups;
- isolate backup credentials from production application credentials;
- define RPO and RTO before launch;
- test tenant-scoped restore;
- test full-service restore;
- document retention and deletion propagation;
- ensure backups do not accidentally reintroduce deleted data beyond the disclosed retention policy.

## 15. Observability and operations

Collect operational signals without collecting unnecessary file content.

**Metrics**
- operation latency and failure rate;
- indexing queue depth and scan duration;
- sync throughput, retries, and conflict rate;
- cloud storage and egress by tenant;
- API latency and error rate;
- worker queue age;
- crash rate and memory usage.

**Logs**
- structured, redacted logs;
- request and correlation IDs;
- operation outcome and stable error code;
- tenant and user identifiers only where necessary and access-controlled;
- no raw file content, secrets, or encryption keys.

**Tracing**
- distributed tracing for cloud request paths;
- trace sampling and retention controls;
- avoid placing filenames or sensitive metadata in span attributes.

Provide user-facing diagnostics that the user can inspect and explicitly export when requesting support.

## 16. Quality attributes and non-functional requirements

Initial targets must be confirmed through benchmarking on representative hardware.

| Attribute | Architectural requirement |
|---|---|
| Offline operation | Core local file operations work without login or internet |
| Data integrity | Verify copy/upload/download results where feasible; use hashes |
| Recovery | Index rebuild and documented recovery for interrupted operations |
| Performance | Streaming and bounded concurrency; no whole-file loading for large files |
| Responsiveness | Long-running work must not block the UI thread |
| Security | Threat model, dependency scanning, static analysis, fuzzing, penetration testing |
| Privacy | Explicit sync roots; no silent upload; minimal telemetry |
| Portability | Native behavior per OS with shared domain logic |
| Accessibility | Keyboard navigation, screen-reader semantics, scalable UI |
| Maintainability | Versioned interfaces, migrations, tests, documented module boundaries |
| Reliability | Retryable operations, cancellation, partial-failure reporting |
| Scalability | Cloud components scale independently when measured demand requires it |

## 17. Testing strategy

### 17.1 Shared core

- unit tests for domain rules, hashes, path handling, and state machines;
- property-based tests for file operations and sync transitions;
- fuzzing for archive and document parsers;
- migration tests for every local database schema version;
- crash/restart tests during copy, move, indexing, and sync.

### 17.2 Platform integration

Test on real supported OS versions and filesystems, including:

- removable media disconnect during operation;
- insufficient disk space;
- locked/open files;
- permission revocation;
- symlinks and unusual filenames;
- case-sensitive and case-insensitive filesystems;
- network share interruption;
- sleep/resume and background restrictions;
- large directory trees and very large files.

### 17.3 Cloud security tests

Mandatory before public launch:

- cross-tenant read/write/list attempts;
- IDOR/BOLA across all object and metadata endpoints;
- cache-key and search-index isolation;
- queue/job tenant-context validation;
- backup and restore isolation;
- share-token guessing, expiry, and revocation;
- privilege escalation and support access audit;
- quota bypass and resource exhaustion;
- encryption and key-rotation tests.

A successful UI test is not evidence of tenant isolation. Tests must exercise service APIs and storage boundaries directly.

## 18. Suggested repository structure

A monorepo is recommended initially to keep cross-platform contracts and shared-core changes coordinated.

```text
grid-file-manager/
├── apps/
│   ├── windows/              # C# / WinUI 3
│   ├── linux/                # Rust / GTK4
│   ├── android/              # Kotlin / Compose
│   └── macos/                # Swift / SwiftUI + AppKit
├── crates/
│   ├── grid-domain/
│   ├── grid-fs/
│   ├── grid-index/
│   ├── grid-hash/
│   ├── grid-duplicates/
│   ├── grid-rules/
│   ├── grid-journal/
│   ├── grid-preview/
│   ├── grid-archive/
│   ├── grid-sync/
│   ├── grid-crypto/
│   ├── grid-connectors/
│   └── grid-ffi/
├── services/
│   ├── api/
│   ├── workers/
│   └── migrations/
├── contracts/
│   ├── openapi/
│   └── schemas/
├── docs/
│   ├── blueprint.md
│   ├── architecture.md
│   ├── threat-model.md
│   └── adr/
├── tests/
│   ├── integration/
│   ├── security/
│   └── fixtures/
├── tooling/
└── README.md
```

This is a proposed structure. It should not force every folder or crate to exist on day one. Keep the initial codebase small and split modules when there is a real ownership or dependency reason.

## 19. Implementation phases

### Phase 0 — Architecture validation

- Build a minimal Rust core library.
- Prove C ABI integration with C# and Swift.
- Prove JNI integration with Kotlin.
- Validate GTK4/GIO filesystem operations on target Linux distributions.
- Test SQLite migrations, indexing, and file watcher reconciliation.
- Validate permission and sandbox constraints on each OS.
- Select and license-review preview/processing libraries.

**Exit criteria:** a file can be enumerated, inspected, hashed, copied, and indexed through each platform adapter without violating OS permissions or blocking the UI.

### Phase 1 — Local-first MVP

- Native file explorer and navigation.
- Basic file operations.
- Desktop dual-pane/tabs where appropriate.
- Batch rename and safe operation preview.
- File inspector, SHA-256, exact duplicate detection.
- Storage overview and large-file finder.
- Tags, workspaces/project bundles, basic search.
- Text/code/Markdown preview and basic archive support.
- Local operation history and rebuildable index.

**Exit criteria:** useful local file management without account, cloud, or internet.

### Phase 2 — Productivity differentiators

- Basic automation engine and dry-run.
- File expiration with safe trash/quarantine behavior.
- Visual duplicate detection and version grouping.
- Timeline, workspace notes, Folder X-Ray.
- PDF/Office and richer image preview.
- Metadata sanitization, encrypted local vault.
- P2P local transfer, annotation, comparison, and batch processing.

**Exit criteria:** features are stable, permission-scoped, recoverable, and benchmarked.

### Phase 3 — Connectivity and GRID Private Cloud

- Account and device registration.
- Tenant and policy service.
- Explicit sync roots and manifest-based sync.
- Object storage, quotas, retention, backup, and restore.
- Cross-tenant isolation test suite.
- GRID Instant Share and remote transfer/relay.
- Monitoring, billing/usage metering, support access audit.

**Exit criteria:** independent security review and successful tenant-isolation, restore, and load tests before general availability.

### Phase 4 — Advanced ecosystem

- SMB/SFTP/WebDAV and selected cloud connectors.
- Node graph, advanced comparison, Parquet viewer, OCR.
- Plugin system with sandbox and permission review.
- Collaboration features and advanced remote connectivity.
- Additional professional image, design, and 3D formats.

**Exit criteria:** each advanced feature has a validated demand case, licensing review, performance budget, and support plan.

## 20. Architecture decisions and open questions

### 20.1 Current proposed decisions

| ID | Decision | Status |
|---|---|---|
| ADR-001 | Native UI per OS; no single cross-platform UI framework | Proposed |
| ADR-002 | Rust shared core for reusable domain and filesystem logic | Proposed; validate PoC |
| ADR-003 | SQLite for local metadata and index | Proposed |
| ADR-004 | Local-first core with optional cloud services | Accepted product direction |
| ADR-005 | No AI dependency in initial release | Accepted product direction |
| ADR-006 | GRID Private Cloud uses strict server-enforced tenant isolation | Mandatory requirement |
| ADR-007 | Cloud backend starts as modular monolith plus workers | Proposed |
| ADR-008 | Manifest-based sync with explicit conflict handling | Proposed |
| ADR-009 | Plugin system deferred until sandbox and permission model are ready | Proposed |

### 20.2 Decisions still required

1. Minimum supported OS versions and hardware profiles.
2. Exact Rust FFI strategy and ABI versioning policy.
3. Local database encryption scope and recovery model.
4. Cloud encryption model: managed encryption at rest, E2EE areas, or both.
5. Authentication methods, MFA, device revocation, and account recovery.
6. Cloud provider and object-storage strategy.
7. Metadata database and queue technology after expected workload modeling.
8. RPO/RTO, retention, data residency, and deletion policy.
9. Pricing tiers, storage quotas, egress limits, and support model.
10. Library/codec licensing and proprietary format support.
11. Plugin sandbox technology and review process.
12. Telemetry defaults, opt-in/opt-out behavior, and retention.

## 21. Definition of architecture readiness

Architecture is ready to move into detailed SRS and implementation planning when:

- each platform has a validated native application skeleton;
- shared-core FFI proof of concept passes on Windows, Android, and macOS;
- Linux integration passes with supported desktop environments;
- local storage schema and migration policy are documented;
- safe file-operation and recovery behavior is tested;
- preview dependencies have a license and security review;
- cloud tenant model and authorization checks are specified;
- encryption and account recovery decisions are documented;
- sync conflict behavior is specified;
- cloud operating costs and service limits are modeled;
- security test plan and release gates are approved.

---

## Appendix A — Key design constraints

- GRID File Manager must not require GRID Private Cloud for local file management.
- A user must explicitly select what is synchronized or shared.
- A tenant identifier is not an authorization token.
- Physical infrastructure may be shared, but tenant data and operations must remain isolated.
- A local index is disposable and rebuildable; original files are authoritative.
- No duplicate, expiration, cleanup, or automation feature may silently destroy user data.
- No previewer may execute active content from an untrusted file.
- No feature may claim universal filesystem, format, or OS capability without a tested capability matrix.
- AI is outside the initial release scope.
