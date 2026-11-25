# GRID File Manager — Development Roadmap

**Document:** `Development-Roadmap.md`  
**Product:** GRID File Manager  
**Version:** 1.0  
**Status:** Proposed delivery baseline  
**Prepared:** 14 November 2026  
**Related documents:** `blueprint.md`, `architecture.md`, `SRS.md`, `database-design.md`, `API-Specification.md`, `OpenAPI.yaml`, `Security-Architecture.md`, `Testing-Strategy.md`

---

## 1. Purpose

Dokumen ini menetapkan urutan pengembangan GRID File Manager dari validasi arsitektur sampai rilis lintas platform dan GRID Private Cloud. Roadmap menggunakan milestone berbasis hasil dan exit criteria, bukan janji tanggal kalender yang belum didukung estimasi kapasitas tim.

GRID File Manager memiliki beberapa permukaan teknis yang berbeda:
- aplikasi native Windows, Linux, Android, dan macOS;
- Rust Shared Core;
- local database dan indexing;
- file operations, preview, automation, vault, dan transfer;
- GRID Private Cloud sebagai layanan opsional.

Karena kompleksitas tersebut, produk tidak boleh dibangun sebagai empat aplikasi penuh secara paralel sebelum fondasi bersama dan integrasi platform terbukti.

## 2. Product and delivery principles

1. **Local-first MVP:** rilis lokal harus bermanfaat tanpa akun, internet, atau cloud.
2. **Shared domain, native experience:** domain logic digunakan bersama bila masuk akal, UI dan OS integration tetap native.
3. **Proof before commitment:** library, format, crypto profile, FFI, dan performa harus dibuktikan lewat PoC.
4. **One vertical slice at a time:** mulai dengan alur kerja kecil yang lengkap, bukan banyak modul yang belum terintegrasi.
5. **Security is a release criterion:** bukan pekerjaan hardening yang ditunda sampai akhir.
6. **Incremental platform rollout:** seluruh platform tetap menjadi target, tetapi validasi dan rilis dapat bertahap.
7. **Cloud is a separate product capability:** GRID Private Cloud tidak boleh menahan rilis local-first.
8. **No AI in initial scope:** tidak ada AI runtime, LLM API, embedding, atau cloud inference pada tahap awal.
9. **Avoid premature microservices:** mulai dari modular monolith dan workers sampai kebutuhan operasional terbukti.
10. **Traceability:** setiap feature harus terkait requirement ID, implementation module, test case, dan release note.

## 3. Delivery model

### 3.1 Workstreams

| Workstream | Responsibility | Primary output |
|---|---|---|
| Product & UX | Scope, workflows, native UX, accessibility, product decisions | Approved user flows and acceptance criteria |
| Shared Core | Rust domain logic, filesystem abstractions, operations, indexing, sync primitives | Versioned Rust crates and FFI |
| Desktop Windows | WinUI 3 UI, Windows APIs, installer, OS integration | Windows application |
| Desktop Linux | GTK4/Libadwaita, GIO, portals, packaging | Linux application |
| Android | Kotlin/Compose, SAF, background work, Keystore | Android application |
| macOS | SwiftUI/AppKit, sandbox/bookmarks, Keychain | macOS application |
| Cloud Platform | Identity, API, tenant, metadata DB, object storage, workers | GRID Private Cloud |
| Security | Threat model, crypto review, secure SDLC, testing | Security evidence and release gates |
| QA & Release | Test automation, platform matrix, release process | Verified builds and release reports |

Satu orang dapat memegang lebih dari satu workstream pada tahap awal, tetapi ownership modul dan acceptance criteria tetap harus jelas.

### 3.2 Engineering delivery unit

Setiap fitur dikembangkan melalui siklus:

```text
Requirement ID
    -> UX / workflow definition
    -> Architecture / ADR impact check
    -> Implementation task breakdown
    -> Unit and component tests
    -> Integration and platform tests
    -> Security/privacy review
    -> Acceptance test
    -> Documentation and release notes
```

Fitur tidak dianggap selesai hanya karena UI telah dibuat. Definition of Done juga mencakup error state, permission state, cancellation/recovery, telemetry/logging review, migration impact, dan test evidence.

## 4. Platform rollout strategy

Semua platform merupakan target produk. Urutan validasi engineering yang disarankan:

1. **Linux reference path:** gunakan Rust Shared Core secara langsung sebagai jalur validasi cepat untuk core dan GIO/GTK.
2. **Windows integration path:** buktikan C# / WinUI 3 dengan C ABI/P/Invoke dan Windows filesystem APIs.
3. **Android integration path:** buktikan Kotlin/JNI, SAF URI permissions, lifecycle, dan WorkManager constraints.
4. **macOS integration path:** buktikan Swift/C ABI, security-scoped bookmarks, sandbox, dan Keychain.

Urutan ini adalah strategi mengurangi risiko integrasi, bukan pernyataan bahwa Linux adalah satu-satunya platform MVP. PoC kecil seluruh platform harus dilakukan sejak awal agar risiko Android/macOS tidak ditemukan terlambat.

### 4.1 Release channel per platform

| Channel | Purpose | Audience |
|---|---|---|
| Internal Development | Frequent developer builds | Engineering |
| Internal Alpha | Feature and integration validation | Internal testers |
| Closed Beta | Real-world feedback with controlled data | Selected users |
| Release Candidate | Final acceptance and regression | QA and release owners |
| General Availability | Public stable release | Customers |

Tidak semua platform harus mencapai GA pada hari yang sama. Release notes dan compatibility matrix harus menyebutkan platform/version yang benar-benar didukung.

## 5. Milestone overview

| Milestone | Name | Main result | Exit gate |
|---|---|---|---|
| M0 | Product & Technical Baseline | Requirement, ADR, UX flows, toolchain and repository conventions approved | Scope and ownership approved |
| M1 | Cross-Platform Feasibility PoC | Rust core, FFI, local DB, permissions, build pipeline proven | Platform feasibility gate passed |
| M2 | Local Foundation | File provider, operations, index, journal, core UI skeleton | Local safety and data integrity passed |
| M3 | Local MVP | P0 features integrated into desktop client(s) and mobile baseline | MVP acceptance passed |
| M4 | Multi-Platform Stabilization | Windows/Linux/Android/macOS native clients reach agreed parity | Platform matrix and release gates passed |
| M5 | Productivity Differentiators | P1 features delivered incrementally | Feature-specific safety and UX gates passed |
| M6 | Private Cloud Beta | Identity, tenant isolation, object storage, upload/download, sync alpha | Cloud beta security gate passed |
| M7 | Private Cloud GA | Quotas, retention, support, backup/restore, operational readiness | Independent assessment and GA gate passed |
| M8 | Advanced Ecosystem | P2/P3 connectors, plugin system, collaboration, advanced previews | Demand, security, licensing and cost validated |

## 6. Phase 0 — Product and engineering baseline

### 6.1 Objectives

- Establish one agreed product scope and priority list.
- Freeze requirement IDs for first MVP increment.
- Define supported OS versions and minimum/recommended hardware targets.
- Establish repository, branch, coding, build, release, and documentation conventions.
- Define initial UX flows for file navigation and core operations.
- Create ADR process for decisions that affect shared core, database, security, or APIs.

### 6.2 Tasks

| ID | Task | Deliverable |
|---|---|---|
| P0-001 | Review Blueprint, Architecture, SRS, Database, API, and Security Architecture for contradictions | Baseline review log |
| P0-002 | Confirm first MVP P0 scope and deferred features | MVP scope decision |
| P0-003 | Define supported OS/version matrix | Platform support policy |
| P0-004 | Define repository and workspace structure | Monorepo skeleton |
| P0-005 | Set formatter, linter, compiler, and CI conventions per language | Engineering standards |
| P0-006 | Define local data/telemetry privacy defaults | Privacy decision record |
| P0-007 | Draft initial desktop/mobile UX flows | UX flow package |
| P0-008 | Define Definition of Ready and Definition of Done | Team delivery policy |
| P0-009 | Create ADR templates and decision log | `docs/adr/` baseline |
| P0-010 | Define threat-model review procedure | Security review checklist |

### 6.3 Exit criteria

- MVP P0 scope is approved.
- No unresolved contradiction exists between local-first and optional cloud requirements.
- Supported platforms and minimum versions are documented, even if some remain provisional for PoC.
- Ownership and acceptance criteria exist for each milestone.
- CI can build a minimal skeleton for every target platform or records a specific blocker.

## 7. Phase 1 — Cross-platform feasibility PoC

This phase is a hard technical gate. Do not start full feature development until critical integration risks are understood.

### 7.1 Shared Core PoC

Build a minimal Rust library that can:
- initialize and shut down;
- expose an ABI version;
- enumerate a selected test directory/provider;
- inspect file metadata;
- calculate SHA-256 using bounded streaming;
- copy a file with progress/cancellation;
- return structured errors;
- open and migrate a SQLite test database;
- emit progress events safely.

### 7.2 Platform PoCs

| Platform | PoC | Risk to validate |
|---|---|---|
| Linux | Rust GTK4/GIO application shell calling shared domain modules | GIO/provider semantics, packaging, desktop portal behavior |
| Windows | WinUI 3 C# app calling Rust C ABI | ABI ownership, P/Invoke, file locks, ACLs, shell integration |
| Android | Compose app calling Rust via JNI and SAF URI | URI grants, JNI lifecycle/threading, background limits |
| macOS | Swift app calling C ABI | Security-scoped bookmarks, sandbox entitlements, memory ownership |

PoCs must test realistic permission denial and revoked access, not only happy-path file reads.

### 7.3 Data and storage PoC

- SQLite migration and foreign key configuration.
- FTS5 availability and fallback.
- Filesystem watcher behavior on supported OSes.
- Index rebuild after app crash.
- Large-file hash/copy with bounded memory.
- Path, symlink, Unicode, case-sensitive and case-insensitive behavior.

### 7.4 Security PoC

- Credential store integration per platform.
- TLS certificate validation for cloud test environment.
- OAuth PKCE native-client flow feasibility.
- PostgreSQL tenant scoping/RLS proof if cloud implementation starts.
- Parser helper process isolation prototype for risky formats.

### 7.5 Exit criteria

- Rust core can be safely called from every target language.
- File operation progress, cancellation, and error ownership are proven.
- Platform permission model is understood and documented.
- SQLite migrations and index rebuild work.
- No critical memory-safety or ABI issue remains open.
- A PoC report records performance, compatibility, limitations, and recommended design changes.

If a PoC fails, revise Architecture/ADR before broad implementation. Do not paper over a platform limitation with unsupported permissions or unsafe workarounds.

## 8. Phase 2 — Local foundation

### 8.1 Work package order

**WP-2A — Runtime and provider foundation**
- app lifecycle;
- platform adapter interfaces;
- local provider;
- removable/provider discovery where supported;
- permission and capability model;
- structured error system.

**WP-2B — Safe file operation engine**
- create/open/copy/move/rename;
- conflict policy;
- batch operations;
- progress/cancellation;
- trash/quarantine;
- operation journal;
- revalidation and recovery metadata.

**WP-2C — Local database and index**
- SQLite migrations;
- provider-aware file references;
- selected indexing scopes;
- incremental update and reconciliation;
- pause/exclusion/rebuild;
- SHA-256 fingerprint store.

**WP-2D — Organization and search**
- tags;
- basic metadata filters;
- filename search;
- exact duplicate grouping;
- large-file finder;
- storage overview.

**WP-2E — Core UX**
- native navigation;
- list/grid/details views as approved;
- desktop tabs and dual-pane;
- file inspector;
- operation preview and error states.

### 8.2 Suggested implementation vertical slices

1. Browse folder -> inspect file -> copy to another selected location -> verify -> journal result.
2. Select multiple files -> preview batch rename -> execute -> report per-item outcomes.
3. Select index scope -> scan -> search by filename -> pause -> restart -> reconcile.
4. Calculate hash -> identify exact duplicates -> select candidate -> move to trash with confirmation.
5. Create workspace -> add file references -> move source file externally -> show broken reference and relink.

### 8.3 Exit criteria

- P0 file operations pass safety and data integrity tests.
- Index is rebuildable and never changes original content.
- Exact duplicate detection uses verified hashes and never auto-deletes.
- Workspace references do not copy/move original files.
- Operation history reflects actual per-file outcomes.
- No internet/account dependency for local P0 workflows.
- Windows/Linux internal alpha can complete core vertical slices if those are the first desktop release targets.

## 9. Phase 3 — Local MVP

### 9.1 MVP feature set

The first public MVP should be deliberately narrower than the full product vision.

**Mandatory P0 capabilities**
- Native file browsing and navigation.
- Basic file operations.
- Desktop dual-pane/tabs where included in first desktop release.
- Batch rename/basic batch operations.
- File inspector and SHA-256.
- Exact duplicate detection.
- Storage overview/large file finder.
- Universal tags.
- Project Bundles/workspaces.
- Basic search and metadata filters.
- Text/code/Markdown preview.
- Basic archive listing/extraction with security limits.
- Operation history.
- Safe-operation preview.
- Local database and rebuildable index.

### 9.2 Release discipline

Do not include a feature merely because a UI mockup exists. A P0 feature must have:
- requirements traced to SRS;
- error/permission states;
- unit and integration tests;
- platform implementation or documented platform exception;
- user help/tooltip where behavior is not obvious;
- migration and data handling reviewed;
- security acceptance evidence.

### 9.3 Exit criteria

- SRS MVP acceptance checklist passes.
- Supported platform/version matrix is published.
- Critical/high security findings are resolved or formally gated.
- Installer/package signatures verify.
- Crash recovery and index rebuild pass.
- Beta feedback has been triaged and blocking defects resolved.
- Backup/export or documented recovery mechanism exists for user-authored GRID metadata where applicable.

## 10. Phase 4 — Multi-platform stabilization

The intent is consistent product capability, not identical UI or unsupported API behavior.

### 10.1 Windows

- validate WinUI 3 workflows and accessibility;
- validate ACLs, UAC, locks, Recycle Bin, Shell context integration;
- confirm signed installer/update;
- test NTFS and removable/network providers supported by release.

### 10.2 Linux

- validate GTK4/Libadwaita UI;
- test GIO providers and desktop portals;
- test supported GNOME and KDE configurations;
- validate Flatpak permission model and package signing;
- confirm filesystem behavior on supported ext4/Btrfs and removable formats as declared.

### 10.3 Android

- finalize SAF-based navigation and file operation UX;
- handle persistable URI permissions and revoked access;
- implement background work under Android scheduling limits;
- test process death, app update, sleep/resume, low storage, and device rotation;
- validate Play distribution policy and app signing.

### 10.4 macOS

- finalize SwiftUI/AppKit workflows;
- implement security-scoped bookmarks and stale bookmark recovery;
- test sandbox entitlements, Keychain, FSEvents reconciliation;
- sign/notarize packages;
- validate supported APFS and external volume cases.

### 10.5 Exit criteria

- each platform passes its compatibility checklist;
- native UI follows OS conventions;
- platform restrictions are reflected in feature capability states;
- no unsupported parity claim exists;
- app update and data migration work on each platform;
- accessibility and performance tests pass against agreed baselines.

## 11. Phase 5 — P1 productivity differentiators

Deliver P1 in controlled increments. Do not release all differentiators as one large batch.

### 11.1 Automation and file lifecycle

Order:
1. deterministic rule model;
2. dry-run and action preview;
3. allowlisted actions;
4. loop prevention and bounded concurrency;
5. execution logs;
6. file expiration with reminders/quarantine/trash;
7. visual workflow builder.

Exit gate: no arbitrary scripts; no automatic destructive or cloud-upload action bypasses consent; rule behavior is auditable.

### 11.2 Duplicate, version, and storage intelligence

Order:
1. visual duplicate comparison;
2. version candidate grouping;
3. text diff for supported formats;
4. storage treemap;
5. timeline with event-source distinction;
6. Folder X-Ray.

Exit gate: exact duplicate vs likely similarity is clearly distinguished; no auto-delete; user data remains intact.

### 11.3 Preview and processing

Order:
1. maintained PDF renderer;
2. selected Office preview approach;
3. common image preview;
4. CSV/log streaming;
5. metadata sanitization copy workflow;
6. image/PDF annotation;
7. batch image conversion with reviewed libraries.

Exit gate: untrusted file parsing is bounded/isolated; source files remain unchanged by default; supported format matrix is published.

### 11.4 Vault and local transfer

- review vault crypto profile and recovery;
- implement encrypted local vault;
- complete local device pairing design;
- implement authenticated LAN transfer;
- add split-screen comparison.

Exit gate: independent crypto review for vault; P2P identity and transfer encryption tests pass; no claim of anti-forensic invisibility.

## 12. Phase 6 — GRID Private Cloud beta

Cloud implementation is a separately gated project. It must not become a dependency for local MVP.

### 12.1 Cloud foundations

1. Select identity provider and configure OAuth PKCE.
2. Establish tenant/user/membership model.
3. Implement device registration and revocation.
4. Implement API Gateway and standard error/rate-limit behavior.
5. Establish PostgreSQL schema, tenant-aware foreign keys, and RLS where chosen.
6. Configure private object storage and short-lived transfer grants.
7. Implement quota reservation and usage ledger.
8. Implement audit event pipeline and support-access policy.
9. Add encrypted backup and restore testing.

### 12.2 Cloud file services

- cloud folder metadata;
- upload sessions and multipart completion;
- download grants;
- version metadata;
- trash/restore;
- share creation and redemption;
- policy and quota enforcement.

### 12.3 Sync implementation

- explicit sync roots;
- sync protocol/version negotiation;
- manifest/reconciliation;
- change feed and cursor;
- resumable transfers;
- idempotent operations;
- conflict detection/resolution;
- tombstone and retention lifecycle.

### 12.4 Mandatory cloud beta gate

- API authorization tests pass.
- Cross-tenant tests cover DB, object storage, cache, search, jobs, backups, restore, and admin/support.
- Upload/download integrity tests pass.
- Sync crash/replay/conflict tests pass.
- Quota race and rate-limit tests pass.
- Incident response and backup restore are rehearsed.
- No critical or unapproved high security issue remains.
- Cloud cost model supports the selected plans and usage limits.

## 13. Phase 7 — GRID Private Cloud general availability

Before GA:
- independent penetration test;
- tenant isolation assessment;
- production KMS and key rotation;
- monitoring and on-call operations;
- tested disaster recovery and RPO/RTO;
- support break-glass process;
- retention/deletion and data residency disclosures;
- customer-facing usage/quota visibility;
- incident communication plan;
- service terms and privacy documentation;
- operational capacity and abuse controls.

## 14. Phase 8 — Advanced ecosystem

Only proceed when user demand and support economics justify it.

Possible candidates:
- SMB/SFTP/WebDAV connectors;
- selected third-party cloud providers;
- Node-Graph View;
- 3D preview;
- advanced PSD/design formats;
- Parquet viewer;
- local OCR;
- advanced version comparison;
- Plugin/Extension System;
- collaboration/comments;
- advanced remote relay;
- app-specific Dependency Guard.

### 14.1 Plugin marketplace gate

Do not build a public marketplace until:
- extension sandbox is implemented;
- permission review is usable;
- package signing and publisher verification work;
- version compatibility is documented;
- vulnerability reporting and revocation processes exist;
- extensions cannot directly access secrets or privileged core internals.

### 14.2 AI policy

AI remains outside initial release and this roadmap does not commit to AI. A later proposal would require separate review of user demand, on-device capability, licensing, model distribution size, privacy, security, performance, and total operating cost.

## 15. Cross-phase dependencies

| Dependency | Blocks | Required proof |
|---|---|---|
| Rust ABI and memory ownership | Windows, Android, macOS integration | FFI/JNI PoC and sanitizer/test evidence |
| Provider-aware file reference model | Index, workspace, sync, connectors | Rename/move/removable/provider tests |
| Safe operation pipeline | Batch ops, automation, expiration | TOCTOU and recovery tests |
| Local DB migration strategy | All persistent local features | Upgrade, interruption, corruption recovery |
| Parser isolation strategy | PDF/Office/image/archive/3D previews | Resource-limit and malicious-file tests |
| Vault crypto and recovery | Encrypted Vault release | Independent design review |
| Identity/tenant authorization | All Cloud API endpoints | AuthZ and cross-tenant test suite |
| Object storage transfer grants | Cloud upload/download | Signed URL and integrity PoC |
| Sync protocol and conflict model | Multi-device synchronization | Offline/replay/conflict test suite |
| Backup and restore model | Cloud GA | Tenant-scoped restore evidence |
| Plugin sandbox | Plugin marketplace | Escape and permission tests |

## 16. Work breakdown and prioritization

Use the Blueprint priority classes but split them into implementable work items.

| Priority | Meaning | Planning rule |
|---|---|---|
| P0 | Required local MVP foundation | Must be implemented or explicitly deferred by product owner |
| P1 | Main differentiators | Add after P0 stability; one feature family per release increment |
| P2 | Advanced capabilities and cloud | Requires feasibility, security, cost, and user-demand review |
| P3 | Experimental/future | No delivery commitment until a separate decision |

Each work item should include:
- SRS requirement IDs;
- UX/design reference;
- impacted architecture modules;
- DB migration requirement;
- API/OpenAPI impact;
- security/privacy classification;
- acceptance tests;
- platform support matrix;
- estimation and owner;
- release notes and documentation.

## 17. Release and change management

### 17.1 Branching and versioning

Recommended approach:
- short-lived feature branches;
- protected main branch;
- release branches only when support needs justify them;
- semantic versioning for application releases where appropriate;
- separately version Shared Core ABI, local DB schema, Cloud API, and Sync Protocol.

These versions are independent:
- app version does not equal database schema version;
- app version does not equal Cloud API version;
- Cloud API version does not equal sync protocol version;
- FFI ABI version must be negotiated by native clients.

### 17.2 Feature flags

Feature flags may control incomplete or staged features, but:
- security controls must not depend solely on client-side feature flags;
- disabled UI is not authorization;
- flags that affect persistence require migration compatibility;
- cloud flags are enforced server-side;
- feature rollout must be reversible where data migration permits.

### 17.3 Release checklist

- requirements and acceptance tests complete;
- full regression pass;
- security/dependency/license checks pass;
- SBOM produced;
- package signed;
- upgrade and rollback/recovery validated;
- release notes and known limitations prepared;
- support/incident owner assigned;
- telemetry reviewed for privacy;
- monitoring and crash reporting ready.

## 18. Risk register

| Risk | Impact | Mitigation |
|---|---|---|
| Shared Core ABI instability | Rework across three foreign-language clients | Keep ABI small, versioned, PoC early |
| Inconsistent provider semantics | Incorrect file operations or lost references | Capability model, provider-specific tests |
| Scope over-expansion | MVP delayed and quality diluted | P0 freeze, one vertical slice at a time |
| Parser vulnerability | Local code execution or data theft | Isolated helpers, fuzzing, resource limits |
| Vault crypto design error | Permanent data loss or exposure | Formal design, independent review, no rushed release |
| Cloud tenant isolation flaw | Cross-customer breach | Tenant-aware DB constraints, RLS, object namespaces, penetration tests |
| Sync conflict/data loss | User trust damage | Immutable versions, explicit conflicts, crash/replay tests |
| Cloud storage/egress cost | Unsustainable margins | Quotas, fair use, usage ledger, cost monitoring |
| Native platform restrictions | Inconsistent feature availability | PoC each OS early, capability-gated UI |
| Proprietary format licensing | Legal/distribution exposure | Library and format license review |
| Plugin compromise | Privileged execution or data exfiltration | Defer marketplace until sandbox is proven |
| Unsupported security claims | Legal and reputational risk | Claim review and documented encryption model |

## 19. Definition of Done

A feature is Done only when:
- associated SRS requirements are implemented or documented as deferred;
- supported platforms and limitations are explicit;
- UI, loading, empty, error, and permission states are implemented;
- cancellation and partial completion are handled where appropriate;
- data migration/recovery impact is reviewed;
- security/privacy review is completed;
- automated tests and manual acceptance evidence pass;
- performance/resource limits are acceptable;
- documentation and release notes are updated;
- no unresolved blocker remains.

## 20. Roadmap governance and open decisions

Product owner and engineering lead must approve:
1. exact first-release P0 scope;
2. minimum supported OS versions;
3. target hardware and performance budgets;
4. initial platform GA sequencing;
5. team capacity and milestone estimates;
6. identity provider and cloud hosting decisions;
7. encryption model and key recovery;
8. cloud region, quotas, retention, and pricing;
9. support model and incident response ownership;
10. P1 feature release order.

Dates and staffing estimates should be added only after PoC scope, team capacity, and dependency estimates are known.

---

## Appendix A — Recommended first engineering sprint sequence

1. Repository skeleton and CI for each native platform and Rust core.
2. Rust core ABI version, create/destroy, status, error, and buffer ownership.
3. Linux direct integration and Windows P/Invoke PoC.
4. Android JNI/SAF and macOS C ABI/bookmark PoC.
5. SQLite migration and provider-aware file reference prototype.
6. Browse/inspect/hash/copy vertical slice.
7. Permission revocation, symlink, lock, and interruption tests.
8. Review PoC findings and update ADRs before expanding scope.

## Appendix B — Non-negotiable delivery invariants

- Do not make cloud a prerequisite for local MVP.
- Do not develop four complete clients before shared core and platform assumptions are validated.
- Do not begin vault release before cryptographic and recovery design review.
- Do not launch GRID Private Cloud before cross-tenant and restore tests pass.
- Do not ship parser-heavy previews without resource limits and hostile-input testing.
- Do not ship a plugin marketplace before sandbox and permission controls exist.
- Do not automatically delete duplicates or execute arbitrary automation scripts.
- Do not add AI to initial release scope.
