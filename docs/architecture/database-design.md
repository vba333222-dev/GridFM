# GRID File Manager — Database Design

**Document:** `database-design.md`  
**Product:** GRID File Manager  
**Version:** 1.0  
**Status:** Proposed database design baseline  
**Prepared:** 14 November 2026  
**Related documents:** `blueprint.md`, `architecture.md`, `SRS.md`

---

## 1. Purpose

Dokumen ini mendefinisikan rancangan data GRID File Manager, termasuk model data lokal pada perangkat, model data layanan GRID Private Cloud, relasi antar-entitas, aturan integritas, indeks, strategi sinkronisasi, retensi, keamanan, dan migrasi database.

Desain ini mengikuti tiga prinsip utama:

1. **Local data dan cloud data merupakan dua domain terpisah.** Fitur lokal tidak boleh bergantung pada database cloud.
2. **File asli tetap menjadi sumber data utama.** Database GRID menyimpan referensi, indeks, metadata aplikasi, dan status operasi; bukan menggantikan file asli.
3. **Setiap data cloud terikat ke tenant.** Isolasi wajib berlaku pada database, object storage, cache, pencarian, worker, backup, restore, dan audit.

Dokumen ini adalah baseline desain, bukan hasil final pemilihan vendor. Skema perlu divalidasi melalui PoC, pengujian performa, threat modeling, serta review kebutuhan bisnis.

## 2. Scope

### 2.1 Termasuk

- Local application database untuk Windows, Linux, Android, dan macOS.
- Metadata index dan search support.
- File references, fingerprints, tags, workspaces, notes, checklist, dan operation journal.
- Automation rules dan execution history.
- Sync metadata untuk fitur yang diaktifkan kemudian.
- GRID Private Cloud relational metadata model.
- Tenant, membership, device, file/folder metadata, versions, sync changes, conflicts, shares, quotas, usage, and audit records.
- Data lifecycle, backup, restore, migration, and access controls.

### 2.2 Tidak termasuk pada tahap ini

- Menyimpan semua isi file lokal di database.
- Menjadikan SQLite lokal sebagai database sinkronisasi antar-platform.
- Menetapkan vendor cloud, object storage, KMS, atau database managed service final.
- Menentukan skema billing/payment secara lengkap.
- Menyimpan password akun pengguna secara langsung dalam tabel aplikasi jika autentikasi dikelola identity provider.
- AI embeddings, semantic index, atau AI-based duplicate classification.
- Menyimpan encryption key mentah di database aplikasi.

## 3. Design decisions and assumptions

| ID | Decision / assumption | Status |
|---|---|---|
| DB-ADR-001 | SQLite menjadi baseline database lokal pada semua platform, dengan penyesuaian lokasi dan kemampuan filesystem per OS. | Proposed |
| DB-ADR-002 | File binary tetap berada di filesystem/provider asal; database menyimpan reference dan metadata. | Accepted |
| DB-ADR-003 | Local index bersifat rebuildable dan bukan source of truth untuk isi file. | Accepted |
| DB-ADR-004 | GRID Private Cloud membutuhkan relational metadata database yang mendukung transaksi dan tenant isolation. | Accepted |
| DB-ADR-005 | PostgreSQL menjadi kandidat awal database cloud karena dukungan transaksi, constraint, JSONB, dan Row-Level Security (RLS). | Proposed; benchmark and review required |
| DB-ADR-006 | Object/file binary di cloud disimpan pada object storage, bukan sebagai BLOB besar di relational database. | Proposed |
| DB-ADR-007 | File references dan object identifiers harus opaque/provider-aware; path bukan identitas permanen. | Accepted |
| DB-ADR-008 | Cloud sync hanya berlaku pada sync roots yang dipilih pengguna. | Accepted |
| DB-ADR-009 | Desain E2EE penuh belum final; baseline database harus membedakan managed encryption at rest dari E2EE. | Open |
| DB-ADR-010 | AI/embedding tables tidak dibuat pada baseline initial release. | Accepted |

### 3.1 Database boundary

```text
+--------------------------- GRID CLIENT ---------------------------+
|                                                                    |
|  Native App                                                        |
|    |                                                               |
|    +--> Local SQLite Database                                      |
|    |      - file index and references                              |
|    |      - tags and workspaces                                    |
|    |      - operation journal                                      |
|    |      - local rules and run history                            |
|    |      - optional sync state                                    |
|    |                                                               |
|    +--> Local Files / User-Granted Providers                       |
|           - original file contents                                 |
|           - removable storage                                      |
|           - network providers                                      |
|                                                                    |
+-----------------------------+--------------------------------------+
                              |
                         HTTPS API
                              |
+-----------------------------v GRID PRIVATE CLOUD -----------------+
| API / Identity / Tenant Authorization                              |
|      |                                                             |
|      +--> Relational Metadata Database                             |
|      |      - tenants and memberships                              |
|      |      - cloud node metadata and versions                     |
|      |      - sync manifests and conflicts                         |
|      |      - shares, quotas, usage, audit                         |
|      |                                                             |
|      +--> Object Storage                                           |
|             - encrypted file blobs                                 |
|             - object versions                                      |
|             - backup/retention objects                             |
+--------------------------------------------------------------------+
```

### 3.2 Data ownership rules

- Local file content is owned and managed by the operating system or storage provider.
- GRID local database data is application metadata and can be rebuilt partially or fully.
- Cloud object content is stored under a tenant-scoped opaque object key.
- Cloud relational records are authorized through the server-side tenant membership and policy model.
- A tenant ID, object ID, file path, URI, or share token is not by itself proof of authorization.
- No client-supplied `tenant_id` may be trusted as authorization context.

## 4. Data domains

| Domain | Location | Purpose | Required in MVP? |
|---|---|---|---|
| Local file index | Local SQLite | Search and file metadata | Yes |
| Local organization | Local SQLite | Tags, workspaces, notes | Yes, according to P0/P1 scope |
| Local operation history | Local SQLite | Audit of GRID-initiated operations | Yes |
| Local rules | Local SQLite | Deterministic automation | P1 |
| Local cache | App cache filesystem | Thumbnails, previews, temporary output | As needed |
| Local vault metadata | Local SQLite + OS key store | Vault configuration and state | P1 |
| Client sync state | Local SQLite | Sync roots, cursors, pending work | Cloud phase |
| Cloud identity and tenant | Cloud relational DB / identity provider | Users, organizations, membership, device registry | Cloud phase |
| Cloud metadata | Cloud relational DB | Files, folders, versions, manifests | Cloud phase |
| Cloud binary objects | Object storage | File contents and versions | Cloud phase |
| Cloud operational data | Cloud relational DB / log platform | Usage, quota, audit, job state | Cloud phase |

## 5. Entity relationship overview

### 5.1 Local application data ERD

```mermaid
erDiagram
    STORAGE_PROVIDERS ||--o{ FILE_ENTRIES : exposes
    FILE_ENTRIES ||--o{ FILE_FINGERPRINTS : has
    FILE_ENTRIES ||--o{ FILE_TAGS : tagged_by
    TAGS ||--o{ FILE_TAGS : assigned_to

    WORKSPACES ||--o{ WORKSPACE_ITEMS : contains
    FILE_ENTRIES ||--o{ WORKSPACE_ITEMS : referenced_by
    WORKSPACES ||--o{ WORKSPACE_NOTES : has
    WORKSPACES ||--o{ WORKSPACE_CHECKLIST_ITEMS : has

    OPERATION_LOGS ||--o{ OPERATION_ITEMS : records
    FILE_ENTRIES ||--o{ OPERATION_ITEMS : involved_in

    AUTOMATION_RULES ||--o{ RULE_RUNS : executes
    RULE_RUNS ||--o{ RULE_RUN_ITEMS : includes

    INDEX_SCOPES ||--o{ INDEX_JOBS : schedules
    STORAGE_PROVIDERS ||--o{ INDEX_SCOPES : indexes

    SYNC_ROOTS ||--o{ SYNC_ITEMS : tracks
    FILE_ENTRIES ||--o{ SYNC_ITEMS : maps
    SYNC_ITEMS ||--o{ SYNC_CONFLICTS : may_have
```

### 5.2 GRID Private Cloud ERD

```mermaid
erDiagram
    CLOUD_USERS ||--o{ TENANT_MEMBERSHIPS : belongs_to
    TENANTS ||--o{ TENANT_MEMBERSHIPS : has
    TENANTS ||--o{ CLOUD_DEVICES : registers

    TENANTS ||--o{ CLOUD_NODES : owns
    CLOUD_NODES ||--o{ CLOUD_NODES : parent_of
    CLOUD_NODES ||--o{ OBJECT_VERSIONS : versioned_as

    TENANTS ||--o{ CLOUD_SYNC_ROOTS : configures
    CLOUD_DEVICES ||--o{ DEVICE_SYNC_STATE : owns
    CLOUD_NODES ||--o{ DEVICE_SYNC_STATE : synchronized_as
    TENANTS ||--o{ SYNC_CHANGES : records
    CLOUD_NODES ||--o{ SYNC_CHANGES : changes

    TENANTS ||--o{ SHARE_LINKS : creates
    CLOUD_NODES ||--o{ SHARE_LINKS : shared_by
    TENANTS ||--o{ TENANT_QUOTAS : configures
    TENANTS ||--o{ USAGE_EVENTS : accrues
    TENANTS ||--o{ AUDIT_EVENTS : audits
```

ERD ini adalah gambaran konseptual. Beberapa tabel dapat digabung atau dipisahkan berdasarkan hasil implementasi dan kebutuhan performa, tetapi batas tenant dan aturan relasi tetap wajib.

## 6. Local database design

### 6.1 Local database baseline

**Proposed engine:** SQLite.

Setiap instalasi aplikasi memiliki database lokal sendiri. Database tidak dibagi langsung melalui network filesystem dan bukan mekanisme untuk sinkronisasi antar-perangkat.

Konfigurasi awal yang disarankan:
- aktifkan foreign key enforcement pada setiap koneksi;
- gunakan transaksi untuk perubahan multi-tabel;
- lakukan schema migration secara berurutan;
- gunakan prepared statements;
- evaluasi WAL mode untuk kebutuhan concurrency dan backup;
- atur busy timeout dan retry yang terbatas;
- jalankan integrity check sesuai kebutuhan dan saat recovery;
- jangan menaruh database aktif pada shared network drive;
- cache dan temporary files disimpan di direktori aplikasi yang sesuai OS.

WAL mode tidak boleh dianggap aman untuk semua media removable, network filesystem, atau skenario backup. Uji pada setiap platform dan filesystem yang didukung.

### 6.2 Local table catalogue

#### Core and provider tables

| Table | Purpose | MVP |
|---|---|---|
| `app_meta` | Schema-independent application metadata and settings version | Yes |
| `storage_providers` | Registered local and external storage providers | Yes |
| `file_entries` | Rebuildable catalog of accessible file/folder references | Yes |
| `file_fingerprints` | Hash values computed for files | Yes |
| `file_metadata` | Optional normalized metadata facts | P1 |
| `index_scopes` | Locations selected for indexing | Yes |
| `index_jobs` | Scan/index job state | Yes |
| `watcher_cursors` | Last observed provider watcher state/checkpoint | Yes |

#### Organization tables

| Table | Purpose | MVP |
|---|---|---|
| `tags` | User-defined tags | Yes |
| `file_tags` | Many-to-many assignment between tags and file references | Yes |
| `workspaces` | Project Bundles/workspaces | Yes |
| `workspace_items` | File/folder references inside a workspace | Yes |
| `workspace_notes` | Notes attached to a workspace or item | P1 |
| `workspace_checklist_items` | Workspace checklist entries | P1 |

#### Operation and automation tables

| Table | Purpose | MVP |
|---|---|---|
| `operation_logs` | One record per GRID-initiated operation | Yes |
| `operation_items` | Per-file result and recovery details | Yes |
| `automation_rules` | Rule definitions and permission scope | P1 |
| `rule_runs` | Each execution of an automation rule | P1 |
| `rule_run_items` | Per-item action outcome | P1 |
| `expiration_policies` | Expiration configuration and grace policy | P1 |

#### Optional feature tables

| Table | Purpose | Phase |
|---|---|---|
| `vault_descriptors` | Vault metadata only; no raw keys | P1 |
| `timeline_events` | Unified view of operation and watcher events | P1 |
| `version_groups` | Candidate file version relationships | P1 |
| `version_group_items` | Files belonging to a version group | P1 |
| `sync_roots` | User-selected cloud sync roots | Cloud phase |
| `sync_items` | Local-to-cloud item mappings and state | Cloud phase |
| `sync_conflicts` | Conflict metadata and resolution state | Cloud phase |
| `plugin_registry` | Installed plugin metadata and permission grants | P2 |

### 6.3 Local schema reference

#### `app_meta`

| Column | Type | Constraints | Description |
|---|---|---|---|
| `key` | TEXT | PK | Setting or metadata key |
| `value` | TEXT | NOT NULL | Value; do not store secrets |
| `updated_at` | TEXT | NOT NULL | UTC timestamp |

Use this table for non-sensitive settings and application metadata only. Tokens, passwords, and encryption keys belong in OS-protected stores.

#### `storage_providers`

| Column | Type | Constraints | Description |
|---|---|---|---|
| `id` | TEXT | PK | GRID provider identifier |
| `provider_type` | TEXT | NOT NULL | `local`, `removable`, `saf`, `smb`, `sftp`, `webdav`, `cloud`, etc. |
| `display_name` | TEXT | NOT NULL | User-visible provider name |
| `capabilities_json` | TEXT | NOT NULL | Supported operations/capabilities |
| `permission_state` | TEXT | NOT NULL | `granted`, `limited`, `revoked`, `unavailable` |
| `scope_reference` | TEXT | NULL | Opaque OS/provider access reference; protect as sensitive |
| `created_at` | TEXT | NOT NULL | UTC timestamp |
| `updated_at` | TEXT | NOT NULL | UTC timestamp |

Do not store passwords or long-lived provider credentials in `scope_reference`. Store supported credentials in the OS credential store and persist only a non-secret lookup reference.

#### `file_entries`

| Column | Type | Constraints | Description |
|---|---|---|---|
| `id` | TEXT | PK | GRID-generated stable local record ID |
| `provider_id` | TEXT | FK → `storage_providers.id`, NOT NULL | Source provider |
| `provider_object_id` | TEXT | NULL | Stable object ID if provider supplies one |
| `canonical_uri` | TEXT | NOT NULL | Provider-aware URI/reference |
| `parent_entry_id` | TEXT | FK → `file_entries.id`, NULL | Parent folder where known |
| `node_type` | TEXT | NOT NULL | `file` or `folder` |
| `name` | TEXT | NOT NULL | Observed file/folder name |
| `normalized_name` | TEXT | NOT NULL | Search/collision normalization |
| `extension` | TEXT | NULL | Normalized extension |
| `mime_type` | TEXT | NULL | MIME/type hint, not trusted as proof |
| `size_bytes` | INTEGER | NULL | File size; NULL for folders/unknown |
| `created_fs_at` | TEXT | NULL | Filesystem/provider creation time |
| `modified_fs_at` | TEXT | NULL | Filesystem/provider modification time |
| `accessed_fs_at` | TEXT | NULL | If available; may be disabled by OS |
| `last_observed_at` | TEXT | NOT NULL | Last successful observation by GRID |
| `is_accessible` | INTEGER | NOT NULL DEFAULT 1 | Current access observation |
| `is_stale` | INTEGER | NOT NULL DEFAULT 0 | Entry may need revalidation |
| `created_at` | TEXT | NOT NULL | GRID record creation |
| `updated_at` | TEXT | NOT NULL | GRID record update |

Important rules:
- `canonical_uri` is a reference, not proof that the file still exists.
- `provider_object_id` may be NULL and may not be stable across providers.
- Revalidate file state before destructive operations.
- `created_fs_at` and `modified_fs_at` are observations from the provider; `created_at` and `updated_at` describe GRID database records.
- Do not assume every platform exposes all timestamps.
- For Android SAF, retain URI grants according to OS rules; do not invent a filesystem path.

#### `file_fingerprints`

| Column | Type | Constraints | Description |
|---|---|---|---|
| `file_entry_id` | TEXT | FK → `file_entries.id`, NOT NULL | File record |
| `algorithm` | TEXT | NOT NULL | e.g. `SHA-256` |
| `digest_hex` | TEXT | NOT NULL | Lowercase digest |
| `size_bytes_at_hash` | INTEGER | NOT NULL | Size when hash was computed |
| `modified_at_hash` | TEXT | NULL | Provider timestamp at hash time |
| `computed_at` | TEXT | NOT NULL | Hash computation time |
| `verification_state` | TEXT | NOT NULL | `verified`, `stale`, `failed` |

Primary key: (`file_entry_id`, `algorithm`).

A fingerprint is valid only for the exact file state that was hashed. If size, identity, or relevant modification evidence changes, mark the fingerprint stale and recompute before using it for destructive or exact-duplicate decisions.

#### `tags` and `file_tags`

`tags`:
- `id` TEXT primary key;
- `name` TEXT not null;
- `normalized_name` TEXT not null unique;
- `color_token` TEXT nullable (store design token, not arbitrary unsafe style);
- `created_at`, `updated_at` TEXT not null.

`file_tags`:
- `file_entry_id` TEXT FK;
- `tag_id` TEXT FK;
- `created_at` TEXT not null;
- primary key (`file_entry_id`, `tag_id`).

Deleting a tag removes tag assignments, not files. Removing a file index record should not delete source content.

#### `workspaces` and `workspace_items`

`workspaces`:
- `id` TEXT primary key;
- `name` TEXT not null;
- `description` TEXT nullable;
- `color_token` TEXT nullable;
- `created_at`, `updated_at` TEXT not null;
- `archived_at` TEXT nullable.

`workspace_items`:
- `id` TEXT primary key;
- `workspace_id` TEXT FK → `workspaces.id`;
- `file_entry_id` TEXT nullable FK → `file_entries.id` with `ON DELETE SET NULL`;
- `provider_id` TEXT nullable FK → `storage_providers.id`;
- `canonical_uri_snapshot` TEXT not null;
- `name_snapshot` TEXT not null;
- `display_order` INTEGER not null default 0;
- `label` TEXT nullable;
- `added_at` TEXT not null;
- `last_validated_at` TEXT nullable;
- `reference_state` TEXT not null (`valid`, `missing`, `offline`, `permission_denied`, `stale`, `needs_relink`).

Use a unique constraint on (`workspace_id`, `file_entry_id`) for non-NULL file references, plus an application-level duplicate-reference check for snapshot-only rows. The URI/name snapshots allow GRID to show a broken reference and offer relinking if an index record is removed or rebuilt.

Workspace membership changes must never trigger move, copy, or delete of source files.

#### `operation_logs` and `operation_items`

`operation_logs` represents a user-initiated or rule-initiated operation.

Suggested columns:
- `id` TEXT primary key;
- `operation_type` TEXT not null (`copy`, `move`, `rename`, `delete_to_trash`, `permanent_delete`, `create`, `batch_rename`, `process`, etc.);
- `initiator_type` TEXT not null (`user`, `automation`, `system`);
- `initiator_id` TEXT nullable;
- `status` TEXT not null (`planned`, `running`, `succeeded`, `partial`, `failed`, `cancelled`);
- `started_at` TEXT not null;
- `finished_at` TEXT nullable;
- `summary_json` TEXT not null;
- `undo_state` TEXT not null (`not_available`, `available`, `expired`, `used`, `partial`);
- `created_at` TEXT not null.

`operation_items`:
- `id` TEXT primary key;
- `operation_id` TEXT FK → `operation_logs.id`;
- `source_file_entry_id` TEXT nullable FK → `file_entries.id`;
- `destination_provider_id` TEXT nullable FK → `storage_providers.id`;
- `destination_uri` TEXT nullable;
- `result_status` TEXT not null (`pending`, `succeeded`, `failed`, `skipped`, `partial`);
- `error_code` TEXT nullable;
- `recovery_metadata_json` TEXT nullable;
- `bytes_processed` INTEGER nullable;
- `completed_at` TEXT nullable.

Do not store file contents, access tokens, passwords, or encryption keys in operation records. Recovery metadata should be minimal and must be revalidated before undo.

#### `automation_rules`, `rule_runs`, and `rule_run_items`

`automation_rules` suggested columns:
- `id` TEXT primary key;
- `name` TEXT not null;
- `description` TEXT nullable;
- `is_enabled` INTEGER not null default 0;
- `trigger_type` TEXT not null;
- `trigger_config_json` TEXT not null;
- `conditions_json` TEXT not null;
- `actions_json` TEXT not null;
- `permission_scope_json` TEXT not null;
- `dry_run_default` INTEGER not null default 1;
- `created_at`, `updated_at` TEXT not null.

`rule_runs` suggested columns:
- `id` TEXT primary key;
- `rule_id` TEXT FK → `automation_rules.id`;
- `run_status` TEXT not null;
- `started_at` TEXT not null;
- `finished_at` TEXT nullable;
- `input_count` INTEGER not null default 0;
- `success_count` INTEGER not null default 0;
- `failure_count` INTEGER not null default 0;
- `skipped_count` INTEGER not null default 0;
- `summary_json` TEXT not null.

`rule_run_items` suggested columns:
- `id` TEXT primary key;
- `rule_run_id` TEXT FK → `rule_runs.id`;
- `file_entry_id` TEXT nullable FK;
- `action_index` INTEGER not null;
- `action_type` TEXT not null;
- `result_status` TEXT not null;
- `result_json` TEXT nullable;
- `error_code` TEXT nullable;
- `executed_at` TEXT nullable.

JSON is appropriate for versioned rule configuration because rule conditions/actions evolve. Frequently queried attributes should be promoted to typed columns with indexes rather than repeatedly parsed from JSON.

#### `index_scopes`, `index_jobs`, and `watcher_cursors`

`index_scopes`:
- `id` TEXT primary key;
- `provider_id` TEXT FK not null;
- `scope_uri` TEXT not null;
- `is_enabled` INTEGER not null default 1;
- `recursive` INTEGER not null default 1;
- `exclude_patterns_json` TEXT not null;
- `last_full_scan_at` TEXT nullable;
- `created_at`, `updated_at` TEXT not null.

`index_jobs`:
- `id` TEXT primary key;
- `scope_id` TEXT FK not null;
- `job_type` TEXT not null (`initial_scan`, `incremental_scan`, `reconcile`, `hash`);
- `job_status` TEXT not null;
- `cursor_json` TEXT nullable;
- `items_seen` INTEGER not null default 0;
- `items_processed` INTEGER not null default 0;
- `started_at` TEXT nullable;
- `finished_at` TEXT nullable;
- `error_code` TEXT nullable.

`watcher_cursors`:
- `id` TEXT primary key;
- `scope_id` TEXT FK not null unique;
- `provider_cursor` TEXT nullable;
- `last_event_at` TEXT nullable;
- `updated_at` TEXT not null.

Watcher events are not guaranteed to be complete or lossless. The indexer must periodically reconcile with the provider.

### 6.4 Local full-text search

SQLite FTS5 may be used for filename and supported extracted text search after confirming it is available in the selected SQLite build.

Recommended separation:
- metadata columns remain in ordinary tables;
- FTS virtual table contains searchable text fields only;
- FTS records are rebuilt from `file_entries` and approved extracted text;
- full-text extraction is opt-in or feature-scoped;
- no local content index is uploaded automatically.

Do not assume every file format can be safely or accurately extracted. Text extraction runs through bounded, isolated handlers.

### 6.5 Local indexing strategy

1. User grants access to a provider/location.
2. GRID creates or updates an `index_scopes` record.
3. Initial scan enumerates provider entries in bounded batches.
4. Each discovered item is upserted into `file_entries`.
5. Hashing is scheduled separately and only for selected scopes/features.
6. Provider events update records incrementally where reliable.
7. Reconciliation catches missed events and stale entries.
8. User can pause, exclude, clear, or rebuild an index without changing source files.

Avoid storing every directory as an absolute path only. Maintain provider-aware URI/reference, parent relationships where available, and provider capability state.

### 6.6 Suggested SQLite DDL baseline

The following is a starting schema fragment for core local tables. It is not a complete generated migration. Production migrations must include all constraints, indexes, error handling, and platform tests.

```sql
PRAGMA foreign_keys = ON;

CREATE TABLE IF NOT EXISTS app_meta (
    key         TEXT PRIMARY KEY,
    value       TEXT NOT NULL,
    updated_at  TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS storage_providers (
    id                TEXT PRIMARY KEY,
    provider_type     TEXT NOT NULL,
    display_name      TEXT NOT NULL,
    capabilities_json TEXT NOT NULL DEFAULT '{}',
    permission_state  TEXT NOT NULL
        CHECK (permission_state IN ('granted','limited','revoked','unavailable')),
    scope_reference   TEXT,
    created_at        TEXT NOT NULL,
    updated_at        TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS file_entries (
    id                 TEXT PRIMARY KEY,
    provider_id        TEXT NOT NULL REFERENCES storage_providers(id) ON DELETE CASCADE,
    provider_object_id TEXT,
    canonical_uri      TEXT NOT NULL,
    parent_entry_id    TEXT REFERENCES file_entries(id) ON DELETE SET NULL,
    node_type          TEXT NOT NULL CHECK (node_type IN ('file','folder')),
    name               TEXT NOT NULL,
    normalized_name    TEXT NOT NULL,
    extension          TEXT,
    mime_type          TEXT,
    size_bytes         INTEGER CHECK (size_bytes IS NULL OR size_bytes >= 0),
    created_fs_at      TEXT,
    modified_fs_at     TEXT,
    accessed_fs_at     TEXT,
    last_observed_at   TEXT NOT NULL,
    is_accessible      INTEGER NOT NULL DEFAULT 1 CHECK (is_accessible IN (0,1)),
    is_stale           INTEGER NOT NULL DEFAULT 0 CHECK (is_stale IN (0,1)),
    created_at         TEXT NOT NULL,
    updated_at         TEXT NOT NULL,
    UNIQUE (provider_id, canonical_uri)
);

CREATE UNIQUE INDEX IF NOT EXISTS ux_file_provider_object
ON file_entries(provider_id, provider_object_id)
WHERE provider_object_id IS NOT NULL;

CREATE INDEX IF NOT EXISTS ix_file_parent_name
ON file_entries(provider_id, parent_entry_id, normalized_name);

CREATE INDEX IF NOT EXISTS ix_file_type_size
ON file_entries(node_type, size_bytes);

CREATE INDEX IF NOT EXISTS ix_file_modified
ON file_entries(modified_fs_at);

CREATE TABLE IF NOT EXISTS file_fingerprints (
    file_entry_id      TEXT NOT NULL REFERENCES file_entries(id) ON DELETE CASCADE,
    algorithm          TEXT NOT NULL,
    digest_hex         TEXT NOT NULL,
    size_bytes_at_hash INTEGER NOT NULL CHECK (size_bytes_at_hash >= 0),
    modified_at_hash   TEXT,
    computed_at        TEXT NOT NULL,
    verification_state TEXT NOT NULL
        CHECK (verification_state IN ('verified','stale','failed')),
    PRIMARY KEY (file_entry_id, algorithm)
);

CREATE INDEX IF NOT EXISTS ix_fingerprint_digest
ON file_fingerprints(algorithm, digest_hex, size_bytes_at_hash)
WHERE verification_state = 'verified';

CREATE TABLE IF NOT EXISTS tags (
    id              TEXT PRIMARY KEY,
    name            TEXT NOT NULL,
    normalized_name TEXT NOT NULL UNIQUE,
    color_token     TEXT,
    created_at      TEXT NOT NULL,
    updated_at      TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS file_tags (
    file_entry_id TEXT NOT NULL REFERENCES file_entries(id) ON DELETE CASCADE,
    tag_id        TEXT NOT NULL REFERENCES tags(id) ON DELETE CASCADE,
    created_at    TEXT NOT NULL,
    PRIMARY KEY (file_entry_id, tag_id)
);

CREATE TABLE IF NOT EXISTS workspaces (
    id          TEXT PRIMARY KEY,
    name        TEXT NOT NULL,
    description TEXT,
    color_token TEXT,
    created_at  TEXT NOT NULL,
    updated_at  TEXT NOT NULL,
    archived_at TEXT
);

CREATE TABLE IF NOT EXISTS workspace_items (
    id                 TEXT PRIMARY KEY,
    workspace_id       TEXT NOT NULL REFERENCES workspaces(id) ON DELETE CASCADE,
    file_entry_id      TEXT REFERENCES file_entries(id) ON DELETE SET NULL,
    provider_id        TEXT REFERENCES storage_providers(id) ON DELETE SET NULL,
    canonical_uri_snapshot TEXT NOT NULL,
    name_snapshot      TEXT NOT NULL,
    display_order      INTEGER NOT NULL DEFAULT 0,
    label              TEXT,
    added_at           TEXT NOT NULL,
    last_validated_at  TEXT,
    reference_state    TEXT NOT NULL
        CHECK (reference_state IN ('valid','missing','offline','permission_denied','stale','needs_relink'))
);

CREATE UNIQUE INDEX IF NOT EXISTS ux_workspace_item_live_reference
ON workspace_items(workspace_id, file_entry_id)
WHERE file_entry_id IS NOT NULL;

CREATE INDEX IF NOT EXISTS ix_workspace_items_order
ON workspace_items(workspace_id, display_order);

CREATE TABLE IF NOT EXISTS operation_logs (
    id             TEXT PRIMARY KEY,
    operation_type TEXT NOT NULL,
    initiator_type TEXT NOT NULL CHECK (initiator_type IN ('user','automation','system')),
    initiator_id   TEXT,
    status         TEXT NOT NULL
        CHECK (status IN ('planned','running','succeeded','partial','failed','cancelled')),
    started_at     TEXT NOT NULL,
    finished_at    TEXT,
    summary_json   TEXT NOT NULL DEFAULT '{}',
    undo_state     TEXT NOT NULL
        CHECK (undo_state IN ('not_available','available','expired','used','partial')),
    created_at     TEXT NOT NULL
);

CREATE INDEX IF NOT EXISTS ix_operation_started
ON operation_logs(started_at DESC);

CREATE TABLE IF NOT EXISTS operation_items (
    id                       TEXT PRIMARY KEY,
    operation_id             TEXT NOT NULL REFERENCES operation_logs(id) ON DELETE CASCADE,
    source_file_entry_id     TEXT REFERENCES file_entries(id) ON DELETE SET NULL,
    destination_provider_id  TEXT REFERENCES storage_providers(id) ON DELETE SET NULL,
    destination_uri          TEXT,
    result_status            TEXT NOT NULL
        CHECK (result_status IN ('pending','succeeded','failed','skipped','partial')),
    error_code               TEXT,
    recovery_metadata_json   TEXT,
    bytes_processed          INTEGER CHECK (bytes_processed IS NULL OR bytes_processed >= 0),
    completed_at             TEXT
);

CREATE INDEX IF NOT EXISTS ix_operation_items_operation
ON operation_items(operation_id, result_status);

CREATE TABLE IF NOT EXISTS index_scopes (
    id                  TEXT PRIMARY KEY,
    provider_id         TEXT NOT NULL REFERENCES storage_providers(id) ON DELETE CASCADE,
    scope_uri           TEXT NOT NULL,
    is_enabled          INTEGER NOT NULL DEFAULT 1 CHECK (is_enabled IN (0,1)),
    recursive           INTEGER NOT NULL DEFAULT 1 CHECK (recursive IN (0,1)),
    exclude_patterns_json TEXT NOT NULL DEFAULT '[]',
    last_full_scan_at   TEXT,
    created_at          TEXT NOT NULL,
    updated_at          TEXT NOT NULL,
    UNIQUE (provider_id, scope_uri)
);

CREATE TABLE IF NOT EXISTS index_jobs (
    id                TEXT PRIMARY KEY,
    scope_id          TEXT NOT NULL REFERENCES index_scopes(id) ON DELETE CASCADE,
    job_type          TEXT NOT NULL,
    job_status        TEXT NOT NULL,
    cursor_json       TEXT,
    items_seen        INTEGER NOT NULL DEFAULT 0,
    items_processed   INTEGER NOT NULL DEFAULT 0,
    started_at        TEXT,
    finished_at       TEXT,
    error_code        TEXT
);

CREATE INDEX IF NOT EXISTS ix_index_jobs_status
ON index_jobs(job_status, started_at);
```

Implementation notes:
- Enable `PRAGMA foreign_keys = ON` on every connection, not only once during database creation.
- Use UTC timestamps in a consistent ISO 8601 representation, preferably RFC 3339 with `Z`.
- Consider storing epoch milliseconds as INTEGER instead of TEXT if query and sorting benchmarks show a benefit; choose one convention consistently.
- Generate opaque IDs in application code or via a reviewed UUID implementation.
- A database row is only GRID metadata; deleting it must never delete a source file or cloud object by itself.
- Workspace references should survive loss of an index row by retaining a URI/name snapshot and becoming `needs_relink`.
- Do not use `ON DELETE CASCADE` in a way that silently removes user-authored workspace membership or audit history. Review every cascade before implementation.
- Avoid `REPLACE` statements when they may delete/reinsert a parent row and trigger cascades; prefer explicit UPSERT semantics.

## 7. GRID Private Cloud database design

### 7.1 Proposed technology

**Candidate:** PostgreSQL for relational metadata and transactions.  
**Binary storage:** object storage compatible with the chosen provider.  
**Queue:** selected later based on workload; queued messages must carry tenant context and be re-authorized by the worker.

The PostgreSQL version, hosting model, extensions, and operational configuration are not final decisions. Validate:
- transaction and concurrency characteristics;
- RLS behavior with the chosen connection pooler;
- backup and point-in-time recovery;
- tenant-scoped restore strategy;
- indexing and query performance;
- failover and operational cost.

### 7.2 Cloud schema catalogue

#### Identity and tenancy

| Table | Purpose | Notes |
|---|---|---|
| `cloud_users` | GRID account profile linked to identity provider subject | No plaintext passwords |
| `tenants` | Personal or organization storage boundary | Server-generated ID |
| `tenant_memberships` | User membership and role in tenant | Unique tenant/user pair |
| `cloud_devices` | Registered devices and revocation state | Store token hashes or external references only |
| `tenant_policies` | Tenant-specific policy/configuration | Versioned policy data |

Identity credentials should preferably be owned by a dedicated identity provider. `cloud_users` stores only the stable external subject and necessary profile/account state.

#### Cloud content metadata

| Table | Purpose | Notes |
|---|---|---|
| `cloud_nodes` | File and folder metadata | Every row has `tenant_id` |
| `object_versions` | Immutable object version records | Object bytes reside in object storage |
| `upload_sessions` | Multipart/resumable upload state | Expire abandoned sessions |
| `cloud_sync_roots` | Explicitly configured cloud sync roots | User/device/tenant authorization applies |
| `device_sync_state` | Last known device state per node | Scoped by tenant and device |
| `sync_changes` | Change log for incremental synchronization | Tenant-filtered cursor |
| `sync_conflicts` | Concurrent change conflict records | Never silently overwrite |

#### Sharing, quotas, audit and operations

| Table | Purpose | Notes |
|---|---|---|
| `share_links` | Expiring/revocable shares | Store token hash, not raw secret token |
| `tenant_quotas` | Storage and transfer policy | Tenant-scoped |
| `usage_events` | Usage metering events | Append-oriented |
| `audit_events` | Security and privileged action audit | Append-only policy |
| `retention_policies` | Retention and purge policy | Versioned |
| `backup_jobs` | Backup/restore orchestration metadata | Tenant and job scoped |
| `background_jobs` | Durable worker task state, if not handled entirely by queue | Tenant context required |

### 7.3 Cloud schema reference

#### `cloud_users`

| Column | Type | Constraints | Description |
|---|---|---|---|
| `id` | UUID | PK | Internal GRID user ID |
| `identity_issuer` | TEXT | NOT NULL | Identity provider |
| `identity_subject` | TEXT | NOT NULL | Stable external subject |
| `email_normalized` | TEXT | NULL | Contact identifier if collected |
| `account_status` | TEXT | NOT NULL | `active`, `suspended`, `pending`, `closed` |
| `created_at` | TIMESTAMPTZ | NOT NULL | UTC |
| `updated_at` | TIMESTAMPTZ | NOT NULL | UTC |

Unique: (`identity_issuer`, `identity_subject`). Do not assume email is a permanent identity key.

#### `tenants`

| Column | Type | Constraints | Description |
|---|---|---|---|
| `id` | UUID | PK | Internal tenant ID |
| `tenant_type` | TEXT | NOT NULL | `personal`, `organization` |
| `display_name` | TEXT | NOT NULL | User-visible tenant name |
| `status` | TEXT | NOT NULL | `active`, `suspended`, `closing`, `closed` |
| `encryption_mode` | TEXT | NOT NULL | `managed_at_rest` or approved future mode |
| `created_at` | TIMESTAMPTZ | NOT NULL | UTC |
| `updated_at` | TIMESTAMPTZ | NOT NULL | UTC |

`encryption_mode` must not claim E2EE unless the product has implemented and independently reviewed the full end-to-end key lifecycle.

#### `tenant_memberships`

| Column | Type | Constraints | Description |
|---|---|---|---|
| `tenant_id` | UUID | FK → `tenants.id`, NOT NULL | Tenant |
| `user_id` | UUID | FK → `cloud_users.id`, NOT NULL | Member |
| `role` | TEXT | NOT NULL | `owner`, `admin`, `member`, `viewer`, etc. |
| `membership_status` | TEXT | NOT NULL | `invited`, `active`, `suspended`, `revoked` |
| `created_at` | TIMESTAMPTZ | NOT NULL | UTC |
| `updated_at` | TIMESTAMPTZ | NOT NULL | UTC |

Primary key: (`tenant_id`, `user_id`). Role names and permissions require a separate authorization policy; a role string alone should not authorize a request.

#### `cloud_devices`

| Column | Type | Constraints | Description |
|---|---|---|---|
| `id` | UUID | PK | Device record |
| `tenant_id` | UUID | FK → `tenants.id`, NOT NULL | Tenant context |
| `user_id` | UUID | FK → `cloud_users.id`, NOT NULL | Registered user |
| `device_name` | TEXT | NOT NULL | User-visible label |
| `platform` | TEXT | NOT NULL | `windows`, `linux`, `android`, `macos` |
| `app_version` | TEXT | NULL | Last reported version |
| `device_status` | TEXT | NOT NULL | `active`, `revoked`, `lost`, `retired` |
| `last_seen_at` | TIMESTAMPTZ | NULL | Last connection |
| `created_at` | TIMESTAMPTZ | NOT NULL | UTC |
| `revoked_at` | TIMESTAMPTZ | NULL | Revocation time |

Unique constraints and foreign keys should prevent a device from being associated with a user who is not a member of the same tenant.

#### `cloud_nodes`

A single tenant-scoped table can represent both folders and files.

| Column | Type | Constraints | Description |
|---|---|---|---|
| `id` | UUID | PK | Opaque cloud node ID |
| `tenant_id` | UUID | FK → `tenants.id`, NOT NULL | Tenant boundary |
| `parent_node_id` | UUID | NULL | Parent folder |
| `node_type` | TEXT | NOT NULL | `file`, `folder` |
| `display_name` | TEXT | NULL | Managed-mode name; optional when encrypted metadata design is used |
| `name_ciphertext` | BYTEA | NULL | Reserved for a separately designed encrypted metadata mode |
| `mime_type` | TEXT | NULL | Hint only |
| `size_bytes` | BIGINT | NULL | Current logical size |
| `current_version_id` | UUID | NULL | Current object version, where applicable |
| `created_by` | UUID | FK → `cloud_users.id`, NOT NULL | Creator |
| `updated_by` | UUID | FK → `cloud_users.id`, NOT NULL | Last editor |
| `created_at` | TIMESTAMPTZ | NOT NULL | UTC |
| `updated_at` | TIMESTAMPTZ | NOT NULL | UTC |
| `deleted_at` | TIMESTAMPTZ | NULL | Soft-delete/tombstone time |

Required integrity:
- composite self-FK (`tenant_id`, `parent_node_id`) → (`tenant_id`, `id`);
- unique (`tenant_id`, `id`) to support composite references;
- add a composite reference from (`tenant_id`, `current_version_id`) to the corresponding object-version key after the version table is created; use a migration-safe/deferred strategy for this circular relationship;
- parent must be a folder, validated by service logic or a carefully designed trigger;
- a node cannot be its own parent;
- all node reads and mutations must be tenant-authorized;
- soft deletion must not immediately erase version/backup records;
- sibling-name uniqueness/normalization must be defined per tenant/provider policy; do not force case-insensitive uniqueness if valid source providers allow case-distinct names.

The display name and folder structure may reveal metadata. Encrypting only file bytes does not provide full metadata privacy.

#### `object_versions`

| Column | Type | Constraints | Description |
|---|---|---|---|
| `id` | UUID | PK | Immutable version ID |
| `tenant_id` | UUID | NOT NULL | Tenant boundary |
| `node_id` | UUID | NOT NULL | Parent node |
| `version_number` | BIGINT | NOT NULL | Monotonic per node |
| `object_key` | TEXT | NOT NULL | Opaque server-generated object key |
| `storage_provider` | TEXT | NOT NULL | Object storage provider identifier |
| `size_bytes` | BIGINT | NOT NULL | Stored size |
| `content_hash_algorithm` | TEXT | NOT NULL | Hash method |
| `content_hash` | TEXT | NOT NULL | Integrity fingerprint |
| `encryption_profile` | TEXT | NOT NULL | Encryption profile identifier |
| `key_reference` | TEXT | NULL | KMS/key-wrapping reference; never raw key |
| `created_by` | UUID | FK → `cloud_users.id`, NOT NULL | Uploader |
| `created_at` | TIMESTAMPTZ | NOT NULL | UTC |
| `retention_until` | TIMESTAMPTZ | NULL | Retention boundary |
| `purged_at` | TIMESTAMPTZ | NULL | Purge completion |

Composite FK (`tenant_id`, `node_id`) → `cloud_nodes(tenant_id, id)`. Unique (`tenant_id`, `node_id`, `version_number`). Object keys must be generated by the service, not directly accepted from clients.

#### `cloud_sync_roots`

Suggested fields:
- `id` UUID primary key;
- `tenant_id` UUID not null;
- `owner_user_id` UUID not null;
- `device_id` UUID nullable;
- `root_node_id` UUID not null;
- `root_status` TEXT not null (`active`, `paused`, `revoked`);
- `sync_policy_json` JSONB not null;
- `created_at`, `updated_at` TIMESTAMPTZ not null.

A sync root records explicit user consent and scope. A server must verify that the user is authorized to configure the selected root.

#### `device_sync_state`

Suggested fields:
- `tenant_id` UUID not null;
- `device_id` UUID not null;
- `node_id` UUID not null;
- `local_revision` TEXT nullable;
- `cloud_version_id` UUID nullable;
- `sync_state` TEXT not null (`current`, `upload_pending`, `download_pending`, `conflict`, `error`, `excluded`);
- `last_synced_at` TIMESTAMPTZ nullable;
- `last_error_code` TEXT nullable;
- `updated_at` TIMESTAMPTZ not null.

Primary key: (`tenant_id`, `device_id`, `node_id`). Composite FKs must ensure all referenced objects belong to the same tenant.

#### `sync_changes`

Suggested fields:
- `id` BIGINT generated identity primary key;
- `tenant_id` UUID not null;
- `node_id` UUID nullable;
- `change_type` TEXT not null;
- `change_payload` JSONB not null;
- `actor_device_id` UUID nullable;
- `created_at` TIMESTAMPTZ not null.

Index: (`tenant_id`, `id`). A client cursor is always queried with tenant authorization and tenant filter. Sequence numbers are not secrets and must never be used as access tokens.

#### `sync_conflicts`

Suggested fields:
- `id` UUID primary key;
- `tenant_id` UUID not null;
- `node_id` UUID not null;
- `device_id` UUID not null;
- `local_revision` TEXT nullable;
- `cloud_version_id` UUID nullable;
- `conflict_type` TEXT not null;
- `conflict_status` TEXT not null (`open`, `resolved`, `dismissed`);
- `resolution` TEXT nullable;
- `created_at` TIMESTAMPTZ not null;
- `resolved_at` TIMESTAMPTZ nullable.

The resolution workflow should preserve both versions until the user or an explicit policy resolves the conflict.

#### `share_links`

Suggested fields:
- `id` UUID primary key;
- `tenant_id` UUID not null;
- `node_id` UUID not null;
- `created_by` UUID not null;
- `token_hash` BYTEA not null unique;
- `password_hash` BYTEA nullable;
- `expires_at` TIMESTAMPTZ not null;
- `max_downloads` BIGINT nullable;
- `download_count` BIGINT not null default 0;
- `share_status` TEXT not null (`active`, `revoked`, `expired`, `exhausted`);
- `created_at` TIMESTAMPTZ not null;
- `revoked_at` TIMESTAMPTZ nullable.

Generate high-entropy random share tokens. Store only a cryptographic hash of the token where practical. Password hashing must use an appropriate password-hashing scheme, not a fast general-purpose digest. Share-token access must be separately scoped and revocable.

#### `tenant_quotas`

Suggested fields:
- `tenant_id` UUID primary key;
- `storage_limit_bytes` BIGINT not null;
- `transfer_limit_bytes` BIGINT nullable;
- `max_devices` INTEGER nullable;
- `max_members` INTEGER nullable;
- `policy_version` INTEGER not null;
- `updated_at` TIMESTAMPTZ not null.

Quota checks must be transaction-safe under concurrent uploads. Do not rely on client-side preflight checks alone.

#### `usage_events`

Suggested fields:
- `id` UUID primary key;
- `tenant_id` UUID not null;
- `event_type` TEXT not null (`object_stored`, `object_deleted`, `egress`, `relay`, `restore`, etc.);
- `quantity` BIGINT not null;
- `unit` TEXT not null;
- `related_object_id` UUID nullable;
- `idempotency_key` TEXT not null;
- `occurred_at` TIMESTAMPTZ not null;
- `recorded_at` TIMESTAMPTZ not null.

Unique (`tenant_id`, `idempotency_key`) prevents duplicate metering on retries. Usage ledger corrections should be represented as adjustment events rather than rewriting historical events without an audit trail.

#### `audit_events`

Suggested fields:
- `id` UUID primary key;
- `tenant_id` UUID nullable for global platform events;
- `actor_user_id` UUID nullable;
- `actor_device_id` UUID nullable;
- `actor_type` TEXT not null (`user`, `service`, `admin`, `support`, `system`);
- `action` TEXT not null;
- `resource_type` TEXT not null;
- `resource_id` TEXT nullable;
- `result` TEXT not null (`allowed`, `denied`, `failed`);
- `request_id` TEXT nullable;
- `reason_code` TEXT nullable;
- `created_at` TIMESTAMPTZ not null.

Audit records should be append-only to application roles. Avoid copying file content, access tokens, raw share tokens, or encryption keys into audit payloads.

### 7.4 Cloud PostgreSQL DDL patterns

The following fragments illustrate tenant-aware keys and row-level security. They are not a complete deployable migration.

```sql
CREATE TABLE tenants (
    id              UUID PRIMARY KEY,
    tenant_type     TEXT NOT NULL
        CHECK (tenant_type IN ('personal', 'organization')),
    display_name    TEXT NOT NULL,
    status          TEXT NOT NULL
        CHECK (status IN ('active','suspended','closing','closed')),
    encryption_mode TEXT NOT NULL
        CHECK (encryption_mode IN ('managed_at_rest','e2ee_future')),
    created_at      TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at      TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE TABLE cloud_nodes (
    id              UUID PRIMARY KEY,
    tenant_id       UUID NOT NULL REFERENCES tenants(id),
    parent_node_id  UUID,
    node_type       TEXT NOT NULL CHECK (node_type IN ('file','folder')),
    display_name    TEXT,
    mime_type       TEXT,
    size_bytes      BIGINT CHECK (size_bytes IS NULL OR size_bytes >= 0),
    created_at      TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at      TIMESTAMPTZ NOT NULL DEFAULT now(),
    deleted_at      TIMESTAMPTZ,
    UNIQUE (tenant_id, id),
    FOREIGN KEY (tenant_id, parent_node_id)
        REFERENCES cloud_nodes (tenant_id, id),
    CHECK (parent_node_id IS NULL OR parent_node_id <> id)
);

CREATE INDEX ix_cloud_nodes_tenant_parent
ON cloud_nodes (tenant_id, parent_node_id, node_type);

CREATE TABLE object_versions (
    id              UUID PRIMARY KEY,
    tenant_id       UUID NOT NULL,
    node_id         UUID NOT NULL,
    version_number  BIGINT NOT NULL CHECK (version_number > 0),
    object_key      TEXT NOT NULL,
    size_bytes      BIGINT NOT NULL CHECK (size_bytes >= 0),
    content_hash    TEXT NOT NULL,
    hash_algorithm  TEXT NOT NULL,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT now(),
    UNIQUE (tenant_id, node_id, version_number),
    UNIQUE (tenant_id, object_key),
    FOREIGN KEY (tenant_id, node_id)
        REFERENCES cloud_nodes (tenant_id, id)
);

ALTER TABLE cloud_nodes ENABLE ROW LEVEL SECURITY;
ALTER TABLE cloud_nodes FORCE ROW LEVEL SECURITY;

CREATE POLICY cloud_nodes_tenant_policy
ON cloud_nodes
USING (
    tenant_id = NULLIF(current_setting('app.tenant_id', true), '')::uuid
)
WITH CHECK (
    tenant_id = NULLIF(current_setting('app.tenant_id', true), '')::uuid
);

ALTER TABLE object_versions ENABLE ROW LEVEL SECURITY;
ALTER TABLE object_versions FORCE ROW LEVEL SECURITY;

CREATE POLICY object_versions_tenant_policy
ON object_versions
USING (
    tenant_id = NULLIF(current_setting('app.tenant_id', true), '')::uuid
)
WITH CHECK (
    tenant_id = NULLIF(current_setting('app.tenant_id', true), '')::uuid
);
```

RLS is defense in depth, not a replacement for application authorization. The API must:
1. authenticate the caller;
2. resolve tenant membership and role on the server;
3. begin a database transaction;
4. set tenant context transaction-locally using a server-controlled value;
5. run tenant-scoped queries;
6. commit or roll back;
7. ensure connection-pool reuse cannot leak tenant context.

The application DB role must not own protected tables and must not have `BYPASSRLS`. Administrative break-glass access must use separate credentials, short-lived authorization, explicit justification, and audit. Test RLS with the exact production connection-pooling mode.

## 8. Tenant isolation design

### 8.1 Mandatory tenant-scoped data

Every tenant-owned cloud resource must contain or be reachable through an enforced tenant boundary, including:

- file and folder metadata;
- object versions and object-storage references;
- upload sessions and multipart parts;
- sync roots, checkpoints, device states, and conflicts;
- search indexes and metadata extraction results;
- thumbnails and preview cache;
- share links and download counters;
- quotas and usage;
- background jobs and queue payloads;
- trash, tombstones, retention and purge records;
- backup/restore jobs and manifests;
- audit and support-access records.

### 8.2 Defense in depth

Use multiple layers:
1. API authentication.
2. Server-side membership and permission check.
3. Tenant-aware service/repository methods.
4. Composite foreign keys that include `tenant_id`.
5. Database RLS where supported.
6. Tenant-aware cache and object key namespaces.
7. Worker authorization and tenant context validation.
8. Tenant-isolated backup/restore procedures.
9. Automated cross-tenant negative tests.

A UUID that is difficult to guess is not authorization. A client must not select another tenant by changing a request parameter.

### 8.3 Cache and object storage keys

All cache keys must include tenant scope or use a tenant-isolated namespace. Object keys must be opaque and generated by the server.

Conceptual format:

```text
tenant/{internal_tenant_id}/objects/{opaque_object_id}
tenant/{internal_tenant_id}/versions/{opaque_version_id}
tenant/{internal_tenant_id}/previews/{opaque_preview_id}
```

Do not expose bucket credentials or raw storage paths to the client. A storage key should not contain user-visible filenames or other unnecessarily revealing metadata.

### 8.4 Cross-tenant tests

At minimum, attempt Client A to:
- list Client B's root;
- read or download Client B's object by ID;
- modify, rename, move, or delete Client B's node;
- fetch Client B's thumbnail or preview;
- search Client B's metadata;
- use Client B's version ID or upload session;
- read or revoke Client B's share;
- query Client B's usage or audit records;
- restore Client B's backup;
- cause a background worker to process Client B's job under Client A's context.

All attempts must be denied and must not disclose whether a protected object exists beyond the service's deliberate error policy.

## 9. Synchronization data model

### 9.1 Core concepts

- **Sync root:** explicitly selected source/destination scope.
- **Sync item:** mapping between a local file reference and a cloud node.
- **Object version:** immutable cloud content version.
- **Change cursor:** position in a tenant-filtered change stream.
- **Conflict:** concurrent or incompatible updates requiring resolution.
- **Tombstone:** deletion marker retained during the configured recovery/retention period.

### 9.2 Sync lifecycle

```text
LOCAL_ONLY
  -> UPLOAD_QUEUED
  -> UPLOADING
  -> CLOUD_CURRENT

CLOUD_ONLY
  -> DOWNLOAD_QUEUED
  -> DOWNLOADING
  -> LOCAL_CURRENT

LOCAL_CHANGED + CLOUD_CHANGED
  -> CONFLICT
  -> USER_OR_POLICY_RESOLUTION

DELETE_REQUESTED
  -> TOMBSTONED
  -> RETENTION_WINDOW
  -> PURGED (after policy and backup rules)
```

### 9.3 Conflict rules

- Do not use silent last-write-wins as the universal resolution policy.
- Preserve the conflicting versions until resolution and retention rules allow removal.
- Record the device and revision information involved.
- A rename/move should be represented as a metadata change when the provider and sync design can do so safely.
- A file content change requires a new content version where versioning is enabled.
- Offline changes must be reconciled when the device reconnects.
- Duplicate uploads must be idempotent or safely deduplicated after content verification.

### 9.4 Idempotency

API and worker operations that may be retried should carry an idempotency key scoped to tenant and operation. The server should persist the operation result sufficiently to avoid duplicate object creation, usage metering, share creation, or deletion.

## 10. Index and query strategy

### 10.1 Local SQLite indexes

Suggested indexes:
- provider + canonical URI uniqueness;
- provider + parent + normalized name for directory listing;
- node type + size for large-file queries;
- modified timestamp for date filters;
- algorithm + digest + size for exact duplicate candidate groups;
- workspace + display order;
- operation start time descending;
- operation ID + result status;
- index job status + start time;
- FTS indexes for filename and explicitly indexed text.

Avoid redundant indexes. Every additional index increases write cost and disk use. Add indexes after examining actual query plans and representative data volumes.

### 10.2 Cloud PostgreSQL indexes

Candidate indexes:
- `(tenant_id, parent_node_id, node_type)` for folder listing;
- `(tenant_id, id)` unique for composite foreign keys;
- `(tenant_id, node_id, version_number)` for version history;
- `(tenant_id, id)` or `(tenant_id, created_at)` for audit/usage pagination;
- `(tenant_id, id)` on change cursor;
- `(tenant_id, device_id, node_id)` for device sync state;
- `(tenant_id, expires_at)` for expiring shares;
- `(tenant_id, status, created_at)` for operational job queues.

Use partial indexes for active/non-deleted records only when query patterns justify them. Partition high-volume append-only tables such as usage/audit/change records only after growth and retention requirements are measured.

### 10.3 Query rules

- Always bind values with parameterized statements.
- Always filter cloud reads and writes by authorized tenant context.
- Paginate large lists; avoid unbounded responses.
- Avoid returning object storage keys or internal encryption references to clients.
- Use stable sorting with cursor pagination for large or changing datasets.
- Avoid N+1 queries in workspace, folder, and version views.
- Do not load entire directory trees, CSV files, or audit history into memory.
- Use query plans and production-like data for performance validation.

## 11. Data classification and sensitivity

| Data class | Examples | Storage rule |
|---|---|---|
| Public app metadata | App schema version, non-sensitive feature flags | Local database |
| Local file metadata | Name, path/URI, size, timestamps, MIME | Local DB; treat as potentially sensitive |
| User organization metadata | Tags, workspace names, notes | Local DB; sync only if explicitly configured |
| File fingerprints | SHA-256 and similarity metadata | Local DB; cloud use must be justified |
| Secrets | Tokens, passwords, key material | OS credential store or managed secrets/KMS; never plain DB |
| Cloud tenant metadata | Tenant ID, membership, quotas | Cloud relational DB with authorization |
| Cloud file metadata | Names, hierarchy, version references | Tenant-scoped DB; encryption/visibility per cloud mode |
| File content | Documents, images, videos, archives | Local provider or tenant-scoped object storage |
| Security audit | Access, denied access, support events | Restricted append-only audit storage |
| Telemetry | Performance and crash signals | Minimize identifiers and sensitive metadata |

Filename, path, workspace name, tags, timestamps, and file hashes can reveal sensitive information. Treat them as confidential even when they are not file contents.

## 12. Data retention and deletion

### 12.1 Local

- Index records may be removed or rebuilt without deleting source files.
- Workspace deletion removes workspace membership and GRID notes according to the user's confirmation; it must not delete referenced files.
- Operation logs should have a configurable retention policy and must not retain sensitive values unnecessarily.
- Preview/thumbnail cache should be rebuildable and size-limited.
- Vault deletion must explain that deleting key material can make encrypted content unrecoverable.
- Expiration rules should first remind, quarantine, or move to trash according to user-selected policy; permanent deletion must be explicit and clearly disclosed.

### 12.2 Cloud

Differentiate:
- active object;
- cloud trash/tombstone;
- retained versions;
- expired share;
- backup copy;
- security audit record;
- usage ledger.

Deletion workflow:
1. authorize tenant/user action;
2. mark node/version as deleted or tombstoned;
3. stop new access according to service policy;
4. apply retention window;
5. purge active object and derivatives when eligible;
6. process backups according to disclosed retention policy;
7. preserve legally/operationally required audit events without retaining file content;
8. record purge completion and failures.

The UI and policy must not claim immediate erasure from all backups unless the backup architecture actually supports it.

## 13. Backup and restore

### 13.1 Local database

- Use SQLite's supported backup mechanism or a coordinated snapshot; do not naively copy a live database file without accounting for WAL state.
- Back up application metadata according to user preference and OS capabilities.
- Keep original files separate from database backup unless the user explicitly includes them.
- Test recovery from database corruption and interrupted migration.
- Provide index rebuild if backup restoration is impossible.

### 13.2 Cloud metadata and objects

- Back up relational database and object storage with consistent retention and lifecycle controls.
- Store backups in a separate security boundary and restrict backup credentials.
- Define RPO and RTO before service launch.
- Test full-service restore and tenant-scoped restore.
- Verify tenant identity and object references during restore.
- Prevent a restore workflow from writing tenant A data into tenant B namespace.
- Audit backup access and restore activity.

## 14. Migration and versioning strategy

### 14.1 Local SQLite migrations

- Use sequential migration IDs, e.g. `0001_initial`, `0002_add_workspace_notes`.
- Maintain a migration ledger table with version, checksum, and applied timestamp.
- Migrations must be transactional when SQLite permits.
- For operations that cannot be transactional, implement safe staging and recovery.
- Test upgrade from every supported released schema version.
- Do not silently downgrade schema.
- Back up or provide recovery before high-risk migrations.
- Rebuildable index data may be dropped/recreated when explicitly safe, but user-authored tags/workspaces/notes must be preserved.

### 14.2 Cloud PostgreSQL migrations

Use expand-and-contract:
1. add backward-compatible schema;
2. deploy code that can read/write compatible forms;
3. backfill data in bounded batches;
4. switch reads/writes;
5. verify counts and constraints;
6. remove obsolete schema only after all services are compatible.

Avoid long locks on high-volume tables. Use online index creation where supported and safe. Every migration requires a rollback or forward-recovery plan.

### 14.3 Schema compatibility

- API contracts and database schema versioning are separate concerns.
- Clients may remain offline for extended periods; sync APIs must handle older compatible clients or require an explicit minimum version.
- Cloud metadata migrations must not invalidate pending sync operations from supported clients.
- Retain compatibility fields and transforms only as long as required and documented.

## 15. Privacy, encryption and secrets

### 15.1 Local database protection

- Store database files in OS-appropriate application data directories.
- Apply OS file permissions and device protection.
- Consider SQLCipher or equivalent database encryption only after evaluating key handling, platform integration, performance, licensing, and recovery.
- Database encryption at rest is not a substitute for filesystem permissions or device security.
- Do not store access tokens, vault passwords, raw symmetric keys, or private keys in normal SQLite tables.
- Store OS credential references, not raw secrets.

### 15.2 Cloud database protection

- Encrypt disks, backups, and object storage using the selected provider's approved encryption/KMS mechanism.
- Restrict database network ingress and application roles.
- Rotate credentials and encryption keys according to policy.
- Use tenant context in KMS encryption context where supported.
- Avoid exposing storage location, key references, or internal object identifiers unnecessarily.

### 15.3 Managed encryption and E2EE

These are distinct service models.

**Managed encryption at rest**
- Relational metadata may be readable by authorized service components.
- Object content is encrypted at rest using managed keys.
- Server-side preview, indexing, thumbnail generation, sharing, and recovery may be possible as disclosed.

**End-to-end encryption**
- Authorized clients perform encryption/decryption.
- Cloud stores ciphertext and cannot perform ordinary content parsing.
- Metadata leakage, folder structure, filenames, file sizes, and change patterns need separate design review.
- Recovery and device enrollment require a deliberate key lifecycle.
- Do not label a service E2EE until that model has been implemented and independently reviewed.

The initial database schema should not imply that E2EE is already implemented merely because an encrypted metadata column exists.

## 16. Performance and capacity planning

Do not select production instance sizes or database tiers from assumptions alone.

Benchmark with realistic datasets:
- 10k, 100k, and 1M local index entries;
- directories with large fan-out and deep nesting;
- many repeated metadata changes;
- large hash queues;
- long offline periods and sync catch-up;
- many tenant records with uneven tenant size;
- bursty upload sessions and share access;
- audit and usage event growth.

Measure:
- list/search latency;
- local DB size and index growth;
- indexing throughput and CPU/memory impact;
- transaction contention;
- sync query latency;
- cloud storage and egress;
- backup/restore duration;
- tenant isolation query overhead.

Set numeric SLOs and capacity thresholds only after the benchmark report is available.

## 17. Operational controls

- Keep database credentials in a secrets manager, never in source code or client apps.
- Separate development, staging, and production databases.
- Use synthetic data in development and staging.
- Restrict production database access to approved service identities.
- Monitor connection pool saturation, slow queries, locks, deadlocks, storage, replication, backup status, and failed jobs.
- Avoid logging SQL bind parameters that may contain filenames, email addresses, tokens, or other sensitive values.
- Review database roles and grants periodically.
- Ensure maintenance and admin scripts require explicit environment selection and confirmation.

## 18. Testing requirements

### 18.1 Local database tests

- foreign-key enforcement;
- migration from previous schema;
- rollback/recovery on interrupted migration;
- index rebuild;
- duplicate hash validity and stale fingerprint invalidation;
- workspace reference behavior after file move/delete/offline;
- batch operation journal accuracy;
- concurrent readers/writers;
- database corruption recovery;
- FTS availability/fallback;
- large index performance.

### 18.2 Cloud database tests

- tenant isolation for every tenant-owned table;
- composite foreign-key rejection of cross-tenant references;
- RLS enforcement using production application role;
- connection pool tenant-context reset;
- concurrent quota reservation;
- idempotent upload and usage metering;
- sync cursor pagination under concurrent writes;
- soft delete, retention, and purge;
- tenant-scoped backup and restore;
- audit event immutability/access;
- migration under representative data volume.

### 18.3 Security tests

- IDOR/BOLA across all tenant resources;
- raw object key and object ID guessing;
- stale/revoked device access;
- share-token expiry, revocation, and brute-force rate limit;
- unauthorized support/admin query;
- worker job with missing or forged tenant context;
- cache namespace collision;
- search index cross-tenant leak;
- backup/restore namespace confusion;
- SQL injection and unsafe dynamic query construction.

## 19. Repository and migration layout

Suggested repository structure:

```text
grid-file-manager/
├── apps/
│   ├── windows/
│   ├── linux/
│   ├── android/
│   └── macos/
├── crates/
│   └── ...
├── database/
│   ├── local/
│   │   ├── migrations/
│   │   ├── schema.sql
│   │   └── seed-dev.sql
│   └── cloud/
│       ├── migrations/
│       ├── rls/
│       ├── indexes/
│       └── seed-dev.sql
├── services/
│   ├── api/
│   └── workers/
├── contracts/
│   ├── openapi/
│   └── schemas/
├── docs/
│   ├── blueprint.md
│   ├── architecture.md
│   ├── SRS.md
│   └── database-design.md
└── tests/
    ├── database/
    ├── tenant-isolation/
    └── migration/
```

Do not add a cloud database migration directory to the active deployment until the cloud phase is approved. The directory layout is preparatory.

## 20. Open decisions

1. Exact SQLite version/build and FTS5 availability on each platform.
2. Whether to encrypt the entire local SQLite database and how keys are recovered.
3. Whether cloud relational database will be PostgreSQL and which major version.
4. Identity provider and authentication subject model.
5. Tenant model for personal accounts, organizations, and shared workspaces.
6. Whether organization hierarchy and nested teams are required.
7. File/folder naming normalization rules across case-sensitive and case-insensitive providers.
8. Whether cloud metadata is managed-readable, client-encrypted, or both by separate storage areas.
9. Object storage provider, bucket topology, versioning, lifecycle and replication.
10. Sync cursor and conflict-resolution API contract.
11. Quota reservation and billing metering semantics.
12. Retention periods for local logs, cloud trash, versions, shares, audit, and backups.
13. Data residency and regional tenant placement requirements.
14. Expected tenant count, files per tenant, average file size, concurrency, and egress.
15. Whether full-text metadata extraction is local-only or offered as an explicitly enabled cloud feature.

## 21. Database design readiness criteria

The design is ready for detailed implementation when:

- local schema is mapped to P0 requirements and approved;
- migrations and rollback/recovery strategy are selected;
- file identity and provider reference behavior are validated on all target OSes;
- index rebuild and FTS fallback are tested;
- workspace, tags, and operation journal semantics are accepted;
- cloud tenant model and membership authorization are finalized;
- cloud schema uses tenant-aware foreign keys and tested authorization;
- object storage key and version lifecycle are defined;
- sync and conflict persistence model is accepted;
- encryption mode and key custody are documented;
- retention, backup, restore, and deletion behavior are approved;
- migration, load, security, and cross-tenant test plans are implemented.

---

## Appendix A — Recommended implementation order

1. `app_meta`, `storage_providers`, `file_entries`.
2. `index_scopes`, `index_jobs`, and indexing reconciliation.
3. `file_fingerprints` and exact duplicate query.
4. `tags`, `file_tags`, `workspaces`, and `workspace_items`.
5. `operation_logs` and `operation_items`.
6. FTS5/search support after build validation.
7. P1 tables: workspace notes, checklists, rules, rule runs, expiration policies, timeline, version groups.
8. Cloud schema only when GRID Private Cloud phase is funded and approved.
9. Tenant security, RLS, object versioning, sync state, quotas, audit and restore tests before cloud beta.

## Appendix B — Critical invariants

- Deleting a `file_entries` row must never delete the actual source file; workspace references retain snapshots and can be relinked.
- Deleting a workspace must never delete its referenced source files.
- A fingerprint is not valid after the file state changes unless revalidated.
- Exact duplicate detection uses verified content hashes and size; it never auto-deletes.
- Local index data is rebuildable.
- Cloud object/version records must be tenant-scoped.
- Tenant relationship integrity must be enforced in database constraints and service authorization.
- A share token is a capability with scope and expiry, not an unrestricted object ID.
- Raw secrets and encryption keys never belong in ordinary database tables.
- File content belongs in filesystem/provider/object storage, not in ordinary relational metadata rows.
- No AI or embedding tables are needed for the initial product baseline.
