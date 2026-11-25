# ADR-0006: Indexing Strategy

| Field | Value |
|---|---|
| ADR ID | ADR-0006 |
| Title | Indexing Strategy |
| Product | GRID File Manager |
| Status | Proposed |
| Date | 2026-11-14 |
| Decision owners | Product Owner and Technical Lead |
| Related ADRs | ADR-0002 Rust Shared Core; ADR-0004 Local Database; ADR-0005 File Provider Abstraction; ADR-0007 Preview Engine |
| Related documents | Product Blueprint; MVP-Scope.md; SRS.md; Technical Architecture; Database Design; Security Architecture; Platform-Support-Matrix.md; Testing-Strategy.md; AGENTS.md |

> **Status note:** This ADR defines the recommended indexing model. The detailed scan scheduler, schema, OS watcher adapters, resource limits, and query implementation must be validated through PoC and benchmarks. The status remains `Proposed` until the decision owners approve the evidence.

---

## 1. Context

GRID File Manager needs a local index to support:
- filename search across user-selected locations;
- metadata filters;
- large-file discovery and storage summaries;
- exact duplicate candidate discovery;
- workspace/reference resolution assistance;
- efficient navigation and reconciliation of previously observed items.

Indexing must operate across Windows, Linux, Android, and macOS. The four platforms do not expose identical filesystem observation mechanisms or permission models.

Examples:
- Linux `inotify` is not recursive by itself and its event queue can overflow, causing events to be lost.
- macOS FSEvents can report dropped events and require a rescan of affected monitored directories.
- Windows filesystems may expose change notification APIs and, for supported volumes and access levels, the NTFS USN Change Journal. Journal records can be discarded or become discontinuous.
- Android SAF is provider-based. Some document providers can notify clients about changes, but availability and behavior depend on the provider; a universal always-on filesystem watcher cannot be assumed.

Therefore, a design that treats watcher events as a complete, ordered, durable history would eventually produce stale or incorrect search results.

The local database is SQLite under ADR-0004. The File Provider abstraction is provider-aware under ADR-0005. Indexing must build on those decisions without turning the index into a new source of truth for the actual filesystem.

The MVP deliberately limits indexing to metadata. Full-text document indexing, OCR, semantic search, embeddings, and AI-based content analysis are outside the MVP.

## 2. Decision drivers

1. Correctness despite dropped, duplicated, delayed, or coalesced watcher events.
2. Respect for user-selected scope and OS/provider permissions.
3. Ability to resume or safely restart interrupted scans.
4. Incremental updates that avoid repeated full-tree scans where reliable provider support exists.
5. Reconciliation when watcher history is incomplete or a provider becomes available again.
6. Low and controllable CPU, memory, disk I/O, and battery consumption.
7. Separation of durable user metadata from rebuildable index data.
8. Scalable enumeration and search without loading entire trees into memory.
9. Explicit freshness and coverage reporting.
10. Cross-platform behavior with provider-specific implementation adapters.
11. No cloud or AI dependency.
12. Safe exact-duplicate identification without automatic deletion.

## 3. Options considered

### Option A — Watcher-only indexing

Subscribe to filesystem/provider events and update the database whenever an event arrives.

**Advantages**
- Can update the index quickly when events are delivered.
- Avoids repeated full scans in stable environments.
- Potentially low steady-state I/O for actively monitored local filesystems.

**Disadvantages**
- Events can be dropped, duplicated, delayed, coalesced, or reordered.
- Some platforms/providers do not offer recursive or persistent watchers.
- The application may be suspended or stopped.
- Watch registrations can fail due to resource limits.
- A watcher does not necessarily describe the full change history.
- Permission loss and volume removal can interrupt observation.

**Assessment:** Rejected as the sole indexing strategy. Watchers are an optimization and invalidation signal, not the source of truth.

### Option B — Periodic full scan only

Repeatedly enumerate every selected location and rebuild the index.

**Advantages**
- Simple correctness model when enumeration completes successfully.
- Does not depend on reliable watcher APIs.
- Can recover from missed events.

**Disadvantages**
- Expensive for large directory trees.
- Causes unnecessary storage I/O and battery use.
- Increases time to convergence for large scopes.
- Can be disruptive on removable, remote, or provider-backed storage.
- Cannot be treated as complete when part of a tree is inaccessible.

**Assessment:** Rejected as the continuous default. Full or scoped scans remain necessary for initial indexing, recovery, and reconciliation.

### Option C — Hybrid scan, watcher, and reconciliation

Perform an initial bounded scan, use provider-native watchers/change streams where available, persist checkpoints and invalidation state, and run scoped reconciliation when events are lost or freshness cannot be established.

**Advantages**
- Combines fast updates with a recovery path.
- Supports platforms without persistent watchers.
- Can resume interrupted scans.
- Makes stale/unknown coverage visible.
- Allows provider-specific optimizations without changing domain semantics.

**Disadvantages**
- More complex scheduler and state model.
- Requires careful handling of scan generations, checkpoints, and races.
- Needs provider-specific watcher adapters and robust reconciliation tests.

**Assessment:** Selected.

### Option D — Delegate all indexing to an operating-system search service

Use Windows Search, Spotlight, Tracker, Android MediaStore, or other OS-specific indexing facilities as the primary index.

**Advantages**
- May reuse existing system indexes.
- Can reduce duplicate local scanning on supported locations.
- Some platforms provide rich native search.

**Disadvantages**
- Coverage, permissions, freshness, result fields, and indexing policies differ.
- System indexes may not cover user-selected virtual providers or app-private locations.
- Data and query behavior can vary by OS configuration.
- A consistent cross-platform GRID experience would be difficult.
- System search services are not a replacement for GRID workspace references, tags, and provider reconciliation.

**Assessment:** Not selected as the primary cross-platform strategy. Native search facilities may be optional accelerators or integrations if they meet privacy and correctness requirements.

## 4. Decision

GRID File Manager will use a **hybrid metadata indexing strategy**:

1. The user explicitly selects a location or provider scope.
2. GRID performs an initial bounded enumeration and metadata scan.
3. The index stores provider-aware references and observation metadata in SQLite.
4. Where supported, a native watcher/change stream marks affected objects or subtrees as dirty.
5. GRID coalesces invalidations and performs targeted provider re-queries.
6. When events may have been lost—or watcher continuity cannot be proven—GRID performs scoped reconciliation.
7. An incomplete or permission-limited scan must never be interpreted as proof that unobserved files were deleted.
8. The index remains rebuildable and never becomes authoritative for current file content or access permissions.

### 4.1 Source-of-truth hierarchy

The following hierarchy applies:

1. **Filesystem/provider at operation time:** authority for whether an object currently exists and whether the app can access it.
2. **Native provider adapter:** authority for current access grants and provider-reported capabilities.
3. **GRID local index:** cached observation used for search, filters, storage summaries, and candidate discovery.
4. **Watcher event:** signal that an observation may be stale; not proof of final state.
5. **GRID user metadata:** tags and workspace membership are durable user-owned metadata and must not be discarded merely because an index row is rebuilt.

The UI must distinguish an indexed observation from a fresh provider verification when that distinction affects an action.

## 5. Scope and indexing levels

### 5.1 Explicit scope

Indexing is limited to locations the user explicitly selects or otherwise authorizes through the platform's native permission model.

The MVP must not:
- silently index every mounted volume;
- crawl user directories without consent;
- follow symlinks/reparse points outside the selected scope by default;
- bypass Android SAF or macOS sandbox access;
- upload index metadata to GRID Private Cloud;
- index network/remote providers in the background without an explicit future feature decision.

A scope record should contain:
- GRID scope ID;
- provider instance and root reference;
- selection/permission state;
- indexing enabled/paused state;
- exclusion rules;
- configured metadata level;
- last complete scan and last reconciliation time;
- watcher/change-stream state;
- current coverage/freshness status.

### 5.2 MVP metadata levels

| Level | Data | MVP status |
|---|---|---|
| Level 0 — Browse only | No persistent recursive index; data is fetched for current navigation | Supported |
| Level 1 — Metadata index | Name, item kind, size and available timestamps/content type/attributes | MVP |
| Level 2 — Exact duplicate candidates | Size grouping and SHA-256 for selected candidate files | MVP, user-controlled/controlled background work |
| Level 3 — Filename search acceleration | Normalized filename fields and database indexes | MVP |
| Level 4 — Document content index | Extracted text from PDF/Office/EPUB/etc. | Out of MVP |
| Level 5 — OCR/semantic/AI index | OCR corpus, embeddings, semantic search, AI-derived metadata | Out of MVP; AI prohibited in MVP |

The indexer must not read every file's content merely to perform Level 1 indexing.

### 5.3 Data retention and exclusions

The user must be able to:
- pause indexing for a scope;
- exclude selected folders where supported;
- remove a scope from indexing;
- rebuild a scope's index;
- see permission/provider limitations;
- clear rebuildable index data without deleting original files or durable workspace/tag data.

Removing a scope from indexing must not automatically delete the original files. The product must define and communicate what happens to workspace references associated with that scope. The recommended default is to retain user-created workspace/tag metadata while marking affected references as no longer actively indexed or currently inaccessible.

## 6. Scan lifecycle

### 6.1 Initial scan

The initial scan should be incremental, bounded, and restartable.

Recommended flow:

1. Confirm the selected root reference and access state.
2. Query provider capabilities and supported metadata fields.
3. Register the provider watcher/change stream before or during enumeration where doing so is supported and safe.
4. Create a scan run with a unique ID and generation.
5. Enumerate directories in bounded pages/batches.
6. Persist observations in short SQLite transactions.
7. Record directory completion, continuation tokens, or provider cursors where available.
8. Queue watcher invalidations received during scanning.
9. Process invalidations after or alongside enumeration.
10. Mark the scan complete only when all in-scope work is complete and there are no unresolved permission/provider errors that invalidate completeness.
11. Run a targeted reconciliation for directories changed during the scan.

The exact ordering of watcher registration and enumeration depends on provider capabilities. The invariant is that GRID must close the scan/watch race by retaining invalidations and reconciling affected directories, not by assuming no changes occurred during the scan.

### 6.2 Interrupted scan

The application may be suspended, closed, killed, crash, lose a volume, or lose permission during a scan.

Requirements:
- completed batches remain committed;
- uncommitted batches are rolled back by SQLite transaction semantics;
- scan state is marked interrupted or resumable;
- a resume cursor is used only if the provider guarantees its validity;
- invalid/expired cursors cause a rescan of the affected subtree or scope;
- a scan is never marked complete merely because the app process ended without an error;
- restart must not produce false deletion events.

On resume, GRID must revalidate scope access and provider identity before continuing.

### 6.3 Scan completion and deletion inference

GRID may infer that an indexed object is no longer present only when:
- its parent directory was successfully and completely enumerated;
- the provider response was complete for that directory;
- access was valid for the entire relevant observation;
- the object was not excluded or hidden by an unresolved provider condition;
- the scan's consistency rules are satisfied.

If a directory is inaccessible, the provider is offline, or enumeration failed, GRID must not mark all previously known children as deleted.

Use states such as:
- `present_observed`;
- `stale_pending_refresh`;
- `inaccessible`;
- `provider_unavailable`;
- `missing_confirmed`;
- `excluded`;
- `scan_incomplete`;
- `reference_unresolved`.

Exact enum values are finalized in the schema and provider contract.

## 7. Incremental change observation

### 7.1 Watchers are invalidation sources

A watcher event should usually mark a file, parent directory, or subtree as dirty and schedule provider re-query. It must not be treated as a fully authoritative snapshot of current item metadata.

Reasons:
- event streams can lose or coalesce events;
- one filesystem operation may produce multiple notifications;
- a rename can affect several cached paths;
- event ordering may not provide enough information to reconstruct the final state;
- an event can arrive after the object has already changed again;
- the app may have been suspended or terminated.

The event processing pipeline should:
1. receive the provider event;
2. validate provider/scope association;
3. translate it into a dirty-object or dirty-subtree marker;
4. coalesce repeated invalidations;
5. schedule a bounded refresh;
6. query current provider state;
7. update or tombstone the index only after successful revalidation;
8. record event continuity/overflow conditions.

### 7.2 Event coalescing

To avoid excessive database writes and provider calls:
- coalesce repeated events for the same object or directory;
- use bounded debounce windows;
- promote many child invalidations into one parent/subtree refresh when more efficient;
- cap pending invalidation memory;
- persist a dirty-scope marker if the queue reaches its limit;
- never silently discard overflow without marking the affected scope as requiring reconciliation.

Exact debounce periods and queue limits must be selected through benchmarks, not hard-coded as universal constants in this ADR.

### 7.3 Platform-specific observation

| Platform | Candidate mechanism | Important limitations and policy |
|---|---|---|
| Windows | Native directory change notifications; optional NTFS USN Change Journal optimization where permitted and supported | Do not assume USN access, journal existence, continuous history, or support on every filesystem. Validate journal ID and continuity. If history is invalid or truncated, reconcile. |
| Linux | inotify through native/GIO integration as appropriate | inotify is not recursive by itself; watches must be managed for subdirectories. Queue overflow loses events. Watch/resource limits and mount changes must be handled. |
| Android | Provider notifications/ContentObserver where supported; provider re-query on foreground/resume | No universal always-on watcher for all SAF providers. Provider notifications are hints; background work is lifecycle/policy constrained. |
| macOS | FSEvents for suitable filesystem scopes; native file coordination/other provider mechanisms where appropriate | Dropped events or must-scan-subdirectories conditions require rescan. Sandbox permission and bookmark lifecycle still apply. |

The existence of a mechanism does not make it mandatory for every provider. Adapter capability state must identify whether change observation is supported and what reliability guarantees are available.

### 7.4 Windows USN Change Journal policy

The NTFS USN Change Journal may reduce the amount of work needed to detect changes on compatible volumes. It is an optional optimization, not a baseline requirement.

- GRID must not create, modify, or delete a system change journal.
- GRID must not require administrator privileges solely to enable indexing.
- The adapter must validate journal identity and sequence continuity.
- A missing, recreated, truncated, unsupported, or inaccessible journal triggers reconciliation.
- USN records indicate change reasons; they are not a reversible file history.
- Other filesystems and non-local providers use their own mechanisms or scan-based reconciliation.

### 7.5 Android provider notifications

Android document providers can expose notification URIs for child-document queries and notify observers when data changes. This capability is provider-controlled, not guaranteed for every location. GRID must therefore fall back to re-querying on navigation/resume and to user-initiated or policy-permitted reconciliation.

## 8. Reconciliation strategy

Reconciliation is the mechanism that restores confidence in the index after watcher loss, app suspension, provider reconnect, permission change, or scan interruption.

### 8.1 Reconciliation triggers

- first indexing of a scope;
- watcher queue overflow;
- watcher restart or failure;
- lost/invalid platform change cursor;
- app restart when watcher continuity cannot be proven;
- return from suspension after an extended interval;
- removable volume reconnect;
- provider account reconnect;
- permission re-grant;
- user-initiated refresh/rebuild;
- periodic verification according to a resource-aware policy;
- detected mismatch between an indexed reference and an operation-time provider query.

### 8.2 Reconciliation levels

| Level | Action | Use |
|---|---|---|
| Object refresh | Re-query one known object and its metadata | Single event or metadata invalidation |
| Parent refresh | Re-enumerate one parent directory | Create/delete/rename/change event |
| Subtree refresh | Re-enumerate a directory and descendants | Directory rename, watcher coalescing, uncertain subtree |
| Scope reconciliation | Re-scan the selected root | Event overflow, cursor discontinuity, broad uncertainty |
| Full rebuild | Clear rebuildable index tables for a scope and re-enumerate | User request or unrecoverable index inconsistency |

Reconciliation should be as narrow as evidence allows. When event loss makes the affected region unknowable, use a broader scan rather than pretending a narrow refresh is sufficient.

### 8.3 Reconciliation and missing items

An object missing from one provider query may be:
- deleted;
- moved;
- renamed;
- inaccessible;
- hidden by provider filtering;
- unavailable because the volume/provider is offline;
- missing due to a query error.

A single failed query is not proof of deletion. Use repeated/parent-scope confirmation where appropriate and preserve an `unknown` or `unresolved` state when certainty cannot be established.

## 9. Index data model and SQLite integration

The database schema is governed by ADR-0004. This ADR defines logical indexing responsibilities only.

### 9.1 Logical entities

A proposed model includes:
- `index_scopes`: selected roots and scope configuration;
- `scan_runs`: scan ID, generation, timestamps, status, counters;
- `scan_checkpoints`: directory/provider continuation state;
- `indexed_objects`: provider-aware reference and observed metadata;
- `indexed_directories`: enumeration/freshness state;
- `dirty_objects`: pending object invalidations;
- `dirty_subtrees`: pending directory/subtree refresh;
- `watcher_state`: provider-specific cursor, journal ID, or continuity state;
- `index_exclusions`: user-configured exclusions;
- `hash_observations`: completed SHA-256 observations and associated file state;
- `duplicate_groups`: derived exact-duplicate groups or queryable grouping state.

These names are illustrative. The final schema must follow `database-design.md`, avoid duplicating authoritative data, and be reviewed before migration.

### 9.2 Durable metadata separation

Do not mix rebuildable index records with durable user-created metadata in a way that makes a rebuild delete user work.

At minimum, logically separate:
- provider observations and index accelerators;
- tags and tag assignments;
- workspaces and Project Bundle membership;
- durable GRID operation journal;
- application configuration.

A scope rebuild may replace index observations. It must preserve tag/workspace records and then reconcile their references to the refreshed provider model.

### 9.3 Transaction policy

- Use short SQLite transactions.
- Persist scan batches atomically.
- Do not hold a transaction while enumerating provider directories or hashing file content.
- Write checkpoint progress with the corresponding committed batch.
- A failed batch must not advance the durable checkpoint past uncommitted work.
- Keep dirty-state/invalidation handling bounded.
- Do not allow an indexing worker to monopolize the database writer.
- Use the SQLite concurrency and durability policy established by ADR-0004.

### 9.4 Index record provenance

Each observation should record enough provenance to assess freshness, such as:
- provider and scope identity;
- observation timestamp;
- scan/run generation;
- source of observation (scan, watcher-triggered refresh, user refresh);
- fields available from the provider;
- last successful verification;
- access/availability state.

Do not invent timestamps or metadata for fields the provider does not supply.

## 10. Search strategy for MVP

### 10.1 MVP search scope

The MVP indexes:
- filename/display name;
- extension/content type where available;
- item kind;
- size where available;
- available modification/creation timestamps;
- selected provider metadata necessary for file filtering.

The MVP does not index:
- PDF/Office/document body text;
- image content;
- audio/video transcripts;
- OCR text;
- semantic embeddings;
- AI-generated labels.

### 10.2 Query path

The baseline query path should use ordinary SQLite tables and indexes for:
- exact name filters;
- prefix/name-key lookups;
- extension/type filters;
- size ranges;
- time ranges;
- provider/scope/path hierarchy filters;
- item-kind filters.

A normalized filename search key may be stored to support documented case/Unicode behavior. The normalization and case-folding policy must be consistent and tested for supported scripts and locales. Do not assume ASCII-only `NOCASE` behavior is sufficient for international filenames.

### 10.3 FTS5 evaluation

SQLite FTS5 may be evaluated for filename token search or a future metadata text index. It is not mandatory for MVP.

If selected:
- document the tokenizer and normalization behavior;
- measure database size and query performance;
- keep indexed fields limited to approved metadata;
- ensure external-content tables or contentless tables remain synchronized;
- include consistency checks/rebuild procedures;
- do not use it to index document contents in MVP.

FTS5 external-content indexes require the application to keep the index synchronized with the content table; inconsistency can produce confusing results. Therefore, FTS5 must not be adopted merely because it is available. The PoC must demonstrate correct update/delete/rebuild behavior.

## 11. Exact duplicate detection

Exact duplicate detection is based on content hash, not file name.

Recommended pipeline:
1. Select candidates within an explicitly indexed scope.
2. Group by known file size to reduce unnecessary reads.
3. Ignore or defer zero-size/unknown-size cases according to a documented rule.
4. Compute SHA-256 using streaming/bounded-memory reads.
5. Store algorithm, digest, observed size, provider reference, observation time, and verification status.
6. Compare file/provider metadata before and after hashing where available.
7. If the object changed during hashing or its reference became stale, mark the hash observation invalid/pending and reschedule.
8. Group only objects with matching SHA-256 and consistent byte length as exact-duplicate candidates.
9. Present candidates for user review.

Rules:
- never automatically delete duplicates;
- never infer exact duplication from name, extension, size, or timestamp alone;
- do not hash every file automatically during initial metadata indexing;
- hashing large files must respect user/resource limits and be pausable;
- do not claim a hash proves two references are the same physical storage object;
- a SHA-256 collision is theoretically possible, so product wording should remain “matching SHA-256 exact-duplicate candidates” rather than an absolute mathematical guarantee.

## 12. Resource and scheduling policy

Indexing must not make the file manager unusable.

### 12.1 Priority classes

Recommended work priorities:

1. **Interactive:** data needed to render the current folder or answer the user's immediate query.
2. **User-requested:** explicit search refresh, duplicate scan, or manual indexing action.
3. **Incremental maintenance:** watcher-triggered refresh and checkpoint continuation.
4. **Background reconciliation:** freshness maintenance when the app is active and resources permit.
5. **Bulk analysis:** broad duplicate hashing or full-scope rebuild.

The scheduler may suspend lower-priority work when interactive work begins.

### 12.2 Resource controls

The MVP must provide:
- pause/resume per scope;
- exclude folder;
- cancel active scan where safe;
- status and progress;
- bounded concurrent provider operations;
- bounded buffers and streaming;
- adaptive behavior for battery/foreground constraints on Android;
- clear indication when work is deferred because the OS/provider is unavailable.

Exact CPU, RAM, I/O, concurrency, and batch-size targets must be established by benchmarks on representative hardware. Do not hard-code universal resource limits based only on assumptions.

### 12.3 Large directories

- Enumerate in provider-supported pages/batches where possible.
- Do not materialize an entire tree in memory.
- Persist progress in bounded transactions.
- Use backpressure between provider enumeration and database writes.
- Keep UI query paths separate from bulk indexing writes.
- Use a continuation token only for as long as its provider contract guarantees validity.
- If a provider has no stable pagination, design a restartable enumeration strategy and test duplicate/skip behavior.

### 12.4 Android lifecycle

Android background indexing must respect OS lifecycle, battery, and execution policies.

- WorkManager may be used for deferrable work where appropriate, but GRID must not promise exact execution time.
- Long user-visible work must use an approved foreground execution pattern when required by the current Android policy.
- Process death must leave checkpoints and scan status consistent.
- Resuming work must revalidate persisted SAF grants and provider references.
- The UI must communicate when a scan is paused, deferred, or incomplete.

## 13. Privacy and security

- Index only user-authorized scopes.
- Do not upload filenames, paths, hashes, metadata, or index records to a cloud service in MVP.
- Treat filenames, directory names, metadata, provider events, and imported index state as untrusted input.
- Do not follow symlinks/reparse points outside the selected scope by default.
- Apply exclusions before reading metadata/content where practical.
- Do not read file contents for metadata-only indexing.
- Hashing must be an explicit/controlled operation with bounded resource use.
- Avoid path/name disclosure in logs and diagnostics.
- Index removal must not delete the source file.
- A permission-denied state must not be converted into `missing_confirmed`.
- Watcher inputs must be validated against the scope/provider before updating records.
- Do not introduce AI, embedding, or third-party indexing APIs into MVP.

## 14. Consequences

### 14.1 Positive consequences

- GRID can keep search and metadata views responsive without requiring watcher reliability.
- Missed events can be repaired through reconciliation.
- The same domain model can operate across providers with different event capabilities.
- Index data can be rebuilt without deleting durable user metadata.
- Resource consumption can be prioritized and controlled.
- Exact duplicate detection has a verifiable content-based basis.
- Index freshness and coverage can be communicated honestly.

### 14.2 Negative consequences and trade-offs

- The hybrid model is more complex than watcher-only or scan-only implementations.
- Initial scans may take significant time for very large scopes.
- Some platforms/providers may only support foreground or user-triggered reconciliation.
- Search results can be stale until reconciliation completes.
- Full rebuilds may consume substantial I/O and battery.
- SQLite write scheduling must balance index ingestion against user metadata writes.
- FTS5 and Unicode search semantics require deliberate validation.

These trade-offs are accepted provisionally to protect correctness, privacy, and responsiveness.

## 15. Validation plan

### 15.1 PoC scope

The indexing PoC should be deliberately limited to a test directory tree and representative provider scopes. It must demonstrate:

1. Create an explicit indexing scope.
2. Perform a restartable initial metadata scan.
3. Persist observations and scan checkpoints.
4. Receive and coalesce provider invalidation events where available.
5. Simulate dropped/overflowed events.
6. Trigger parent/subtree/scope reconciliation.
7. Simulate permission revocation and provider offline states.
8. Resume after app restart without false deletion.
9. Rebuild index data while preserving tags/workspaces.
10. Run filename and metadata queries against a large synthetic dataset.
11. Compute SHA-256 for selected duplicate candidates using bounded memory.
12. Pause/cancel indexing and measure interactive responsiveness.

### 15.2 Platform-specific PoC evidence

| Platform | Required evidence |
|---|---|
| Windows | Directory change notification behavior; optional USN feasibility/permissions; journal discontinuity fallback; non-NTFS fallback |
| Linux | Recursive watch management; inotify overflow handling; watch-limit behavior; mount/unmount and reconciliation |
| Android | SAF enumeration and persisted grant behavior; provider notification where available; foreground/resume re-query; process-death recovery |
| macOS | FSEvents event handling; dropped-event and must-scan-subdirectories rescan; bookmark/permission changes |
| All | SQLite batch ingestion, scan generation/checkpoint safety, search performance, rebuild preservation |

### 15.3 Acceptance criteria

This ADR may move to `Accepted` when:
- initial scans are bounded, restartable, and report completeness accurately;
- watcher events only invalidate/trigger re-query and are not treated as authoritative history;
- overflow/discontinuity triggers the correct reconciliation scope;
- permission denial and provider offline do not cause false deletion;
- index rebuild preserves tags, workspaces, and other durable GRID metadata;
- search remains responsive during controlled background indexing;
- resource usage is measured on representative devices;
- exact duplicate candidates use SHA-256 and are never auto-deleted;
- Android lifecycle limitations are represented honestly;
- the Product Owner and Technical Lead approve scan, reconciliation, and freshness policy.

## 16. Implementation rules for coding agents

While this ADR is `Proposed`:

- Treat hybrid scan + watcher + reconciliation as the recommended architecture.
- Never treat watcher events as a complete history.
- Never infer deletion from an incomplete or permission-limited scan.
- Never mark a scan complete when provider enumeration was incomplete.
- Never follow symlinks/reparse points outside the authorized scope by default.
- Do not index file contents in MVP.
- Do not add OCR, embeddings, semantic search, or AI indexing.
- Do not hash every file automatically during initial indexing.
- Do not automatically delete duplicate candidates.
- Do not let bulk indexing monopolize SQLite writes or the UI.
- Do not discard watcher overflow without marking a scope for reconciliation.
- Do not delete durable user metadata during index rebuild.
- Do not choose fixed resource limits or debounce values without benchmarks.
- Do not mark this ADR `Accepted` automatically.

After acceptance:
- implement provider-specific watcher adapters behind the provider boundary;
- keep scan and reconciliation logic in testable domain/application services;
- persist checkpoints atomically with committed scan batches;
- keep indexing status and freshness visible to the UI;
- add regression tests for every observed event-loss or stale-index bug.

## 17. Revisit conditions

Revisit this ADR if:
- a platform/provider exposes a reliable durable change stream that materially simplifies reconciliation;
- indexing scale exceeds the current SQLite design;
- a full-text search engine becomes necessary for a committed product requirement;
- content indexing is approved as a separate feature;
- Android/provider lifecycle policies materially change;
- benchmarks show the proposed scan or resource policy is inadequate;
- the product adds remote/cloud indexing.

Any changed strategy must be recorded in a new ADR that supersedes this one. Do not rewrite the original decision history.

## 18. References

- Linux `inotify(7)` — recursive watch limitations and queue overflow: https://man7.org/linux/man-pages/man7/inotify.7.html
- Apple File System Events Programming Guide — dropped events and rescan behavior: https://developer.apple.com/library/archive/documentation/Darwin/Conceptual/FSEvents_ProgGuide/UsingtheFSEventsFramework/UsingtheFSEventsFramework.html
- Microsoft Learn — Change Journals: https://learn.microsoft.com/en-us/windows/win32/fileio/change-journals
- Microsoft Learn — Change Journal Records and record retention/semantics: https://learn.microsoft.com/en-us/windows/win32/fileio/change-journal-records
- Microsoft Learn — Change Journal Identifier and continuity: https://learn.microsoft.com/en-us/windows/win32/fileio/using-the-change-journal-identifier
- Microsoft Learn — `FileSystemWatcher.Error` and buffer overflow: https://learn.microsoft.com/en-us/dotnet/api/system.io.filesystemwatcher.error
- Android Developers — `DocumentsProvider` and child-document change notifications: https://developer.android.com/reference/android/provider/DocumentsProvider
- SQLite FTS5 — external-content consistency requirements: https://www.sqlite.org/fts5.html
- ADR-0002: Rust Shared Core.
- ADR-0004: Local Database.
- ADR-0005: File Provider Abstraction.
- ADR-0007: Preview Engine.
- `MVP-Scope.md`.
- `database-design.md`.
- `Testing-Strategy.md`.
- `Security-Architecture.md`.
- `Platform-Support-Matrix.md`.
- `AGENTS.md`.

---

## Approval

| Role | Name | Decision | Date |
|---|---|---|---|
| Product Owner | TBD | Pending | TBD |
| Technical Lead | TBD | Pending | TBD |
| Rust/Core Engineering Review | TBD | Pending | TBD |
| Windows Engineering Review | TBD | Pending | TBD |
| Linux Engineering Review | TBD | Pending | TBD |
| Android Engineering Review | TBD | Pending | TBD |
| macOS Engineering Review | TBD | Pending | TBD |
| Database / Persistence Review | TBD | Pending | TBD |
