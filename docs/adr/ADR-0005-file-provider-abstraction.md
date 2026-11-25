# ADR-0005: File Provider Abstraction

| Field | Value |
|---|---|
| ADR ID | ADR-0005 |
| Title | File Provider Abstraction |
| Product | GRID File Manager |
| Status | Proposed |
| Date | 2026-11-14 |
| Decision owners | Product Owner and Technical Lead |
| Related ADRs | ADR-0001 Native Platform Strategy; ADR-0002 Rust Shared Core; ADR-0003 FFI Integration; ADR-0004 Local Database; ADR-0006 Indexing Strategy |
| Related documents | Product Blueprint; MVP-Scope.md; SRS.md; Technical Architecture; Database Design; Security Architecture; Platform-Support-Matrix.md; AGENTS.md |

> **Status note:** This ADR defines the recommended provider model and operation contract. It remains `Proposed` until provider adapters are prototyped and tested on target platforms. The model must not be interpreted as a promise that every provider supports every operation.

---

## 1. Context

GRID File Manager must work with file collections exposed by different operating systems and storage providers.

At first glance, files appear to share a common model: a path, a name, a size, and a set of read/write operations. That model is insufficient for a cross-platform file manager.

Examples:

- Windows desktop applications may work with filesystem paths and native file handles. Packaged application access can also involve user-selected files/folders, picker APIs, and retained access lists. Some capabilities may be restricted or revoked.
- Linux desktop applications may use POSIX paths, but GIO also represents virtual filesystems and remote locations through `GFile` identifiers and URIs. A `GFile` object is an identifier, not proof that a file exists or is accessible.
- Android Storage Access Framework (SAF) exposes documents and folders through content URIs and document-provider IDs. Providers can expose different operation capabilities, and persisted URI permission does not guarantee that a document will continue to exist or remain at the same location.
- macOS sandboxed applications may require security-scoped bookmarks to retain user-authorized access to files or folders across launches. Access must be started and stopped through the appropriate security-scope lifecycle.

The Rust Shared Core therefore cannot treat `PathBuf` as the universal identity of a file. It also cannot assume all providers support list, read, write, rename, move, trash, permanent delete, random access, change watching, or persistent references.

GRID needs an abstraction that provides:
1. A common domain vocabulary for references, capabilities, operations, and results.
2. Native provider adapters that preserve the semantics of each operating system/provider.
3. Runtime capability discovery rather than hard-coded assumptions.
4. Explicit permission and reference lifecycle handling.
5. Accurate reporting of unsupported, partial, cancelled, stale, and failed operations.
6. A provider contract that supports local-first MVP needs without forcing cloud storage into the initial architecture.

## 2. Decision drivers

1. Preserve native OS/provider permission models.
2. Avoid path-only identity assumptions.
3. Represent local, virtual, removable, and future remote providers without pretending they are identical.
4. Discover capabilities at runtime and at the correct object/operation scope.
5. Preserve operation semantics and report partial results honestly.
6. Support stable references for workspaces where the provider offers a suitable mechanism.
7. Handle permission revocation, offline providers, removable media, stale identifiers, and moved/deleted objects.
8. Keep platform-specific API calls in native adapters.
9. Allow shared domain rules and tests in Rust.
10. Avoid forcing cloud, SMB, SFTP, or WebDAV into the MVP.
11. Keep indexing and file operations bounded and responsive.
12. Make security-sensitive access grants difficult to leak through logs or exports.

## 3. Options considered

### Option A — Universal path-based abstraction

Represent every item as a path string or Rust `PathBuf`.

**Advantages**
- Simple for ordinary local filesystems.
- Easy to pass between many native and Rust APIs.
- Familiar to developers and suitable for many Linux/Windows/macOS local operations.

**Disadvantages**
- Android SAF document URIs are not ordinary filesystem paths.
- macOS sandbox access may depend on security-scoped authorization, not merely the URL/path text.
- GIO can represent virtual filesystems and remote resources through URIs.
- Paths can change after rename/move and may be ambiguous across providers.
- A path string does not prove authorization or current existence.
- It loses provider-specific identity and capability semantics.

**Assessment:** Rejected as the universal model. A path may be one locator used by a provider adapter, but it is not a sufficient cross-platform file identity.

### Option B — Universal URI-only abstraction

Represent every resource as a URI.

**Advantages**
- Can represent filesystem and non-filesystem locations.
- Has broad use across platform APIs and virtual providers.
- Avoids assuming every provider has a conventional path.

**Disadvantages**
- URI syntax alone does not provide authorization or a persistent permission grant.
- Some OS-specific references require additional opaque state, such as security-scoped bookmarks or persisted URI permission.
- URI normalization and equality do not guarantee provider object identity.
- A URI does not define which operations are supported or what their semantics are.
- Some native APIs use handles or provider IDs that should not be reduced to a string URI.

**Assessment:** Rejected as the complete model. A URI may be part of a provider locator, but reference state and authorization must be modeled separately.

### Option C — Provider-aware reference and capability abstraction with native adapters

Represent each item using an opaque provider identity, provider-scoped locator/reference, optional stable provider object identifier, and access-scope metadata. Native adapters implement provider operations and report capabilities and operation results.

**Advantages**
- Preserves provider-specific identity and access mechanisms.
- Allows common domain semantics without forcing identical capabilities.
- Supports SAF URIs, GIO URIs, filesystem paths/handles, and macOS bookmarks through adapters.
- Makes unsupported operations explicit.
- Can support additional providers later without rewriting domain concepts.
- Allows the Shared Core to stay independent from UI and permission prompts.

**Disadvantages**
- More complex than a path-only model.
- Requires adapter contracts and capability discovery.
- Provider identity and access grants need lifecycle management.
- Some operations will differ in guarantees and require explicit result semantics.
- Testing requires provider fakes and real platform integration tests.

**Assessment:** Selected.

### Option D — Adopt an existing virtual filesystem framework as the sole abstraction

Use one library/framework as the universal provider implementation.

**Advantages**
- Could reduce custom adapter code for supported backends.
- May provide common read/write/copy primitives.
- Can accelerate support for a known subset of providers.

**Disadvantages**
- May not preserve native permission and lifecycle semantics on every OS.
- Coverage and maturity differ by backend.
- Some frameworks are path-centric or do not expose all native capabilities.
- Introduces dependency, licensing, maintenance, and platform-integration risks.
- Still requires adapters for SAF, bookmarks, native file handles, and security scopes.

**Assessment:** Not selected as the architecture's sole provider model. Individual libraries may be evaluated for specific adapters after compatibility, security, and licensing review.

## 4. Decision

GRID File Manager will implement a **provider-aware File Provider abstraction**.

The architecture has four layers:

1. **Domain reference model:** provider-aware references and stable domain identifiers.
2. **Provider contract:** operations, capability discovery, metadata, streams, and structured results.
3. **Native provider adapters:** platform-specific OS/provider integrations and permission lifecycle.
4. **Application services:** coordinate operations, progress, journal, workspace, indexing, and UI behavior.

The Rust Shared Core owns provider-neutral domain contracts and orchestration where appropriate. Native applications own OS-specific provider APIs, access grants, handles, and lifecycle.

### 4.1 Provider kinds

The initial provider taxonomy may include:

| Provider kind | Examples | MVP status |
|---|---|---|
| Local filesystem | NTFS/ReFS, ext4, APFS, other supported mounted filesystems | MVP |
| Removable/local mounted storage | USB drive, SD card, external disk | MVP where platform/provider access permits |
| Platform document provider | Android SAF / `DocumentsProvider` | MVP on Android |
| Desktop virtual filesystem | GIO-backed location/URI | Conditional on tested backend |
| Network filesystem | Mounted SMB/NFS or equivalent | Conditional; not a special GRID remote connector in MVP |
| Remote protocol provider | SMB/SFTP/WebDAV direct integration | Later |
| GRID Private Cloud provider | Optional future GRID service | Later |
| Third-party cloud provider | Official provider API integration | Later |

A provider kind describes a family of behavior. A specific provider instance may have different capabilities and permission state.

### 4.2 Reference model

A file reference must represent identity and access scope separately from its current display path/name.

Conceptual fields:

```text
FileReference
  reference_id              // GRID-generated local reference ID
  provider_instance_id      // identifies a configured provider instance
  provider_kind             // local_fs, saf, gio, mac_bookmark, etc.
  provider_object_id        // opaque provider-scoped object ID, when available
  locator                   // opaque provider-specific locator/URI/path token
  parent_reference_id       // optional GRID reference to parent
  observed_name             // last observed display name; not identity
  observed_kind             // file, directory, unknown
  observed_metadata         // optional cached metadata
  access_state              // unknown, available, denied, revoked, offline, stale
  reference_state           // current, moved, missing, unresolved, invalid
  last_verified_at          // last successful provider observation
```

This is a logical model, not a requirement to serialize every field exactly as shown.

Rules:
- `reference_id` is a GRID-local identifier, not an OS file ID.
- `provider_instance_id` scopes the reference to a specific provider instance/account/root where applicable.
- `provider_object_id` is opaque and only meaningful within its provider's documented scope.
- `locator` is an access/lookup mechanism, not proof of existence or permission.
- `observed_name` and cached metadata may become stale and must not be treated as immutable identity.
- Access grants and secrets must not be logged or exported casually.
- Provider references may require native opaque state that cannot be reconstructed from a path alone.

### 4.3 Separate reference identity from permission grant

A file reference and an access grant are related but not identical.

The reference identifies what the application last knew about an object. The access grant expresses what the OS/provider currently authorizes.

The adapter must be able to report:
- reference resolves and access is available;
- reference exists but access is denied or revoked;
- reference cannot be resolved;
- provider is unavailable/offline;
- object is no longer found;
- access is read-only;
- access is available only for a limited lifecycle.

The Shared Core must not infer permission merely because a reference record exists in SQLite.

### 4.4 Capability discovery

Capabilities must be discovered for the relevant provider and, where needed, the specific object or parent folder.

Conceptual capabilities:

```text
ProviderCapabilities
  can_list_children
  can_read
  can_stream_read
  can_seek_read
  can_create_file
  can_create_directory
  can_write
  can_append
  can_replace
  can_copy
  can_move
  can_rename
  can_trash
  can_permanently_delete
  can_restore
  can_query_metadata
  can_query_content_type
  can_query_hash
  can_watch_changes
  can_persist_reference
  can_resolve_moved_reference
  supports_batch_operation
  supports_atomic_replace
  supports_same_provider_move
  supports_cross_provider_copy
  supports_random_access
```

The exact capability list and field types will be finalized in the provider contract.

Rules:
- `true` means the provider currently reports support for the specific operation in the current context; it is not a guarantee that the operation cannot later fail.
- `false` means known unsupported.
- `unknown` means not yet determined; the UI must not present the operation as guaranteed.
- Capabilities may change when permissions are revoked, a provider goes offline, a removable volume is removed, or an account logs out.
- Object-level capabilities can differ between files and directories.
- The provider must still handle operation-time failures even after reporting a capability as supported.
- UI actions must be derived from current capabilities and access state, then revalidated when the operation executes.

## 5. Provider operation contract

The abstraction should express user intent and structured outcomes, not pretend that every provider uses the same low-level API.

### 5.1 Read/navigation operations

Required conceptual operations:
- resolve a stored reference;
- enumerate children of a directory;
- query metadata;
- open a read stream;
- optionally seek or read ranges when supported;
- query provider capabilities;
- query parent/child relationships where supported.

Large file reads must use streaming or bounded buffers. Do not load full file content just to inspect metadata or calculate a hash.

### 5.2 Write and file-management operations

The provider contract may support:
- create file/directory;
- open write stream;
- replace/write using an explicit conflict policy;
- copy;
- move;
- rename;
- trash;
- permanent delete;
- restore from trash where supported.

These operations must not be assumed equivalent across providers.

### 5.3 Staged write and replace

Where supported, prefer a staged write/replace mechanism:
1. create a temporary/staging object in the destination provider or an approved temporary location;
2. write content;
3. flush/close and validate according to the operation contract;
4. commit/replace using the provider's supported mechanism;
5. clean up the staged object on failure when safe.

However:
- not every provider supports atomic replace;
- cross-provider transfer is generally a copy followed by a separately authorized delete, not one atomic move;
- a failed cleanup may leave a partial/staging artifact and must be reported;
- a provider's commit semantics must be documented and tested.

Do not claim universal atomicity.

### 5.4 Copy and move semantics

The domain should distinguish:
- same-provider copy;
- same-provider move/rename;
- cross-provider copy;
- cross-provider move intent.

A cross-provider move is normally implemented as:
1. read source;
2. write destination;
3. verify destination according to the chosen policy;
4. request source deletion only after explicit user intent and successful destination completion.

If source deletion fails, report `copied_but_source_retained` or an equivalent partial result. Do not label the operation a successful move.

The user must be told when a provider cannot preserve metadata, timestamps, permissions, alternate streams, resource forks, or other extended attributes.

### 5.5 Delete and trash

Trash and permanent delete must be separate operations.

- Prefer provider/OS trash or recycle-bin behavior when supported.
- If trash is unavailable, explain the fallback before using permanent deletion.
- Permanent deletion requires an explicit destructive confirmation.
- Do not promise recovery or undo when the provider does not provide it.
- Directory deletion and recursive deletion require explicit policy and a preview where the impact is broad.
- A partial recursive deletion must report which items were removed and which remain.

## 6. Platform adapter requirements

### 6.1 Windows adapter

The Windows adapter may use native Windows file APIs and, where appropriate to the app packaging model, Windows Storage APIs.

Requirements:
- distinguish packaged and unpackaged deployment behavior;
- use file/folder picker and retained-access mechanisms where required;
- do not assume broad filesystem access is always available;
- treat access denial and permission changes as normal runtime states;
- handle ACLs, file locks, sharing violations, reparse points, removable volumes, and network locations;
- preserve path encoding and long-path semantics supported by the chosen API;
- do not treat a path string as proof of access;
- report provider and filesystem capabilities accurately.

A WinUI packaged app may have access restrictions that differ from an unpackaged desktop application. The final support matrix must specify the deployment model and tested behavior before broad filesystem support is promised.

### 6.2 Linux adapter

The Linux adapter may use:
- standard filesystem APIs for supported local paths;
- GIO/GFile for virtual filesystems and URI-based providers;
- portal APIs where application sandboxing requires user-mediated access.

Requirements:
- do not assume every GFile URI maps to a local POSIX path;
- use GIO asynchronous operations when required to keep the main loop responsive;
- treat `GFile` construction as reference creation, not proof that the underlying object exists or is accessible;
- preserve URI/provider identity for non-local backends;
- handle mount/unmount, remote provider availability, permission errors, and watcher limitations;
- distinguish a GIO operation from a raw filesystem operation when semantics differ.

The Linux MVP support list must identify which GIO backends are tested. GIO availability alone does not mean every backend is supported by GRID.

### 6.3 Android adapter

The Android adapter will use SAF as the primary mechanism for user-selected document and directory access, with MediaStore or other platform APIs only for explicitly appropriate use cases.

Requirements:
- retain the document URI and provider/document identity in a provider-aware reference;
- persist URI permissions only when the user and platform grant the appropriate persistable flags;
- track the granted read/write modes separately;
- verify the grant and resolve the URI when an operation is attempted;
- handle provider removal, account logout, moved/deleted documents, and revoked grants;
- inspect provider-reported document flags/capabilities before presenting operations;
- do not assume all providers support rename, move, delete, copy, thumbnails, metadata, or seeking;
- use streaming access where available;
- handle operations through lifecycle-aware execution and report interruption/partial results honestly;
- do not request broad storage access as a substitute for SAF where SAF is appropriate.

Persisted URI permission does not guarantee that the referenced document will always remain available. A document may be moved or deleted by the provider/user. The application must distinguish lost access from missing content.

### 6.4 macOS adapter

The macOS adapter will use FileManager and relevant Foundation/AppKit APIs, with security-scoped bookmarks and security-scoped URL access where required by App Sandbox.

Requirements:
- acquire access through native user selection or another approved platform mechanism;
- create and persist appropriate security-scoped bookmark data when persistent sandbox access is needed;
- resolve bookmarks and detect stale bookmark state;
- start access before using a security-scoped URL and stop access when finished;
- manage access lifecycle with `defer`/RAII-style cleanup patterns where practical;
- handle bookmark resolution failures and code-signing/entitlement requirements;
- do not treat the bookmark bytes or resolved URL as a universal cross-device file identity;
- handle external volume removal and permission changes.

App-scoped bookmarks may be tied to the signing identity of the app that created them. Bookmark data therefore must not be treated as a portable permission token for another app or another device.

## 7. Provider identity and file identity rules

### 7.1 No global file ID assumption

GRID must not assume that a provider object ID, inode, file ID, path, URI, or bookmark is globally unique or permanent.

A provider-specific ID may be stable only within:
- one provider instance;
- one account;
- one root/document tree;
- one volume;
- one app authorization scope;
- or another provider-defined context.

The reference model must include the scope needed to interpret it.

### 7.2 File identity hints

For local filesystems, an adapter may expose an identity hint such as device+inode or a platform file identifier where available. This is a hint scoped to the relevant filesystem/volume and observation time, not a universal identity.

Do not use:
- file name alone;
- path alone;
- size alone;
- timestamps alone;
as a definitive identity key.

### 7.3 Relink behavior

When a reference becomes unresolved:
1. mark it as unresolved/stale/missing with a reason;
2. keep the user's workspace/tag metadata;
3. offer explicit relink/search where appropriate;
4. ask the user to confirm the replacement target;
5. update the reference only after confirmation;
6. record the relink operation in the GRID journal.

Do not silently relink to a same-named file. A matching name or size is only a candidate signal, not proof that the user intended that replacement.

## 8. Metadata model

Provider metadata is not uniform. The abstraction should distinguish:
- required GRID metadata;
- optional normalized metadata;
- provider-specific metadata.

Possible normalized fields:
- display name;
- item kind;
- MIME/content type;
- extension;
- size, if known;
- created/modified/accessed timestamps, if provided;
- hidden/read-only state, if provided;
- parent reference;
- provider-specific identity hint;
- last observation time.

Rules:
- Each optional field must represent `unknown`/`not provided` separately from a real zero/false value.
- Timestamps must preserve available precision and provenance where practical.
- Do not infer that a missing timestamp means epoch zero.
- Do not claim that normalized metadata exactly preserves all provider metadata.
- Extended attributes, ACLs, resource forks, alternate data streams, and cloud-specific metadata require provider-specific handling and are outside the universal baseline.

## 9. Change observation and reconciliation

Provider watchers are optimizations, not the source of truth.

- A watcher may deliver duplicate, delayed, coalesced, or missing events.
- A provider may not support watching at all.
- Events can arrive while access is revoked or a volume is offline.
- App suspension or process death can interrupt observation.
- A watch event must not directly trigger destructive action without revalidation.

The indexing subsystem must periodically reconcile observed metadata with provider enumeration. Watch support and reconciliation policy are detailed in ADR-0006.

## 10. Operation result model

Every provider operation must return a structured result with:
- operation ID;
- source/destination references where applicable;
- final status;
- completed/skipped/failed item counts;
- provider error category and safe diagnostic context;
- whether output was verified and by which method;
- whether source data remains;
- whether cleanup remains pending;
- whether the result is partial or uncertain;
- timestamps and duration where available.

Suggested statuses include:
- `completed`;
- `completed_with_warnings`;
- `partial`;
- `skipped`;
- `unsupported`;
- `permission_denied`;
- `reference_stale`;
- `provider_unavailable`;
- `conflict`;
- `cancelled`;
- `failed`.

Exact enum names and serialization belong to the shared domain/provider contract.

Do not map a provider error into `completed` merely because some bytes or items were processed.

## 11. Security and privacy requirements

- Native adapters must enforce OS permission and sandbox rules.
- A reference does not itself grant access.
- Access grants and bookmark/URI authorization metadata must be stored only in protected application-private storage and must not be emitted in logs.
- Do not put raw security-scoped bookmark data, access tokens, or sensitive provider URIs into diagnostic logs.
- Validate locator and URI schemes; reject unexpected schemes where a feature does not support them.
- Prevent path traversal and symlink/reparse-point escapes during recursive operations and archive extraction.
- Revalidate source and destination authorization immediately before sensitive operations.
- Prevent time-of-check/time-of-use errors by using native handles/streams and provider APIs where possible.
- Do not follow symlinks/reparse points outside a user-selected scope unless the user explicitly chooses a documented behavior.
- Do not treat provider metadata as trusted content.
- Avoid arbitrary shell execution to implement provider behavior.
- A failed permission check must not trigger an attempt to access the same object through a broader, undisclosed permission path.

## 12. Consequences

### 12.1 Positive consequences

- The model can represent filesystem paths, URIs, document IDs, and security-scoped references without conflating them.
- Provider-specific limitations become visible and testable.
- Shared domain behavior can work across platforms without assuming identical file operations.
- Android SAF and macOS sandbox access can be handled through native adapters.
- Future GIO/network/cloud providers can be added without redesigning the core reference model.
- Workspace references can survive app restarts where the provider offers a persistence mechanism.

### 12.2 Negative consequences and trade-offs

- The provider contract is more complex than a single path API.
- Some actions will be unavailable on some providers.
- The UI must handle more states and explain why an operation is unavailable.
- Relinking and stale-reference handling require product UX.
- Cross-provider moves may be copy-plus-delete operations with partial failure.
- Provider-specific tests are required for every supported adapter.
- A provider-aware abstraction does not guarantee that every provider can be indexed or watched.

These trade-offs are accepted because hiding them would produce unsafe or misleading file-management behavior.

## 13. Validation plan

### 13.1 Provider PoC

Implement a small provider test suite that demonstrates:

1. A local filesystem provider can enumerate, query metadata, stream-read, create, copy, rename/move, and delete test fixtures within its supported scope.
2. A Linux GIO provider can represent a URI-backed resource without converting every URI to a POSIX path.
3. An Android SAF adapter can enumerate a user-selected tree, persist access when permitted, query document flags, and detect revoked/lost access.
4. A macOS adapter can resolve a security-scoped bookmark, start/stop access, and detect stale/unresolvable bookmark state.
5. The Windows adapter can use user-selected locations and handle permission denial according to its packaging model.
6. The same domain operation contract tests can run against fake providers.
7. Capability state changes are detected between discovery and operation execution.
8. Cross-provider copy and move report partial outcomes correctly.
9. File identity remains scoped to the provider and does not depend only on path or name.
10. Watcher events can be reconciled with a fresh enumeration.

### 13.2 Required provider contract tests

- Provider offline/unavailable.
- Permission denied.
- Permission revoked after reference persistence.
- Stale or missing reference.
- File externally renamed or moved.
- File externally deleted.
- Removable volume removed.
- Provider account signed out.
- Unsupported operation.
- Capability changes between query and execution.
- Name conflict.
- Destination read-only.
- Disk full.
- Source changes during copy/hash.
- Partial batch failure.
- Cancellation during stream read/write.
- Cross-provider copy success but source delete failure.
- Unicode names and unusual path/URI encodings.
- Symlink/reparse-point traversal behavior.
- Directory enumeration pagination/large collection.
- Provider that does not expose size or timestamps.
- Provider that does not support watchers.
- App restart with persisted references.
- Android persisted permission after reboot and after document move/delete.
- macOS stale bookmark and start/stop access lifecycle.

### 13.3 Acceptance criteria

This ADR may move to `Accepted` when:
- the provider-aware reference model is implemented in a small vertical slice;
- no common contract assumes every object has a filesystem path;
- native adapters preserve platform permission semantics;
- capability discovery and operation-time revalidation work;
- partial/cancelled/unsupported results are represented consistently;
- Android SAF and macOS security-scoped access lifecycle are demonstrated;
- GIO virtual-resource handling is not path-forced;
- Windows deployment/permission behavior is documented for the selected packaging model;
- the Product Owner and Technical Lead approve the abstraction boundary.

## 14. Implementation rules for coding agents

While this ADR is `Proposed`:

- Treat provider-aware references and native adapters as the required PoC direction.
- Do not use `PathBuf` as the universal file identity.
- Do not treat a URI as proof of access or persistent permission.
- Do not treat a stored reference as proof that the target still exists.
- Do not assume all providers support rename, move, trash, delete, seek, watch, or metadata.
- Do not silently replace a stale workspace reference with a same-named file.
- Do not implement cross-provider move as an atomic operation unless the provider proves that guarantee.
- Do not bypass SAF, sandbox, bookmark, or Windows permission boundaries.
- Do not store access grants or bookmarks in logs.
- Do not finalize provider interface method names until a provider PoC has validated them.
- Do not change the ADR status automatically.

After acceptance:
- Keep OS/provider access in the native adapter.
- Keep shared operation states and validation in domain contracts.
- Add contract tests for every provider adapter.
- Update the Platform Support Matrix whenever provider capabilities or limitations change.

## 15. Revisit conditions

Revisit this ADR if:
- a provider framework can demonstrably preserve native permission and identity semantics with lower maintenance cost;
- a new provider category is added that cannot fit the current reference model;
- a platform changes its file access or sandbox model;
- reference persistence is unreliable for a target platform;
- cross-provider operations require stronger transactional semantics;
- provider capability discovery proves insufficient for safe UI decisions.

Any change must be recorded in a new ADR that supersedes this one. Historical decisions must not be silently rewritten.

## 16. References

- Android Developers — Storage Access Framework / Document Providers: https://developer.android.com/guide/topics/providers/document-provider
- Android Developers — Access documents and other files from shared storage: https://developer.android.com/training/data-storage/shared/documents-files
- Apple Developer Documentation — CFURL and security-scoped bookmarks: https://developer.apple.com/documentation/CoreFoundation/CFURL
- Apple Developer Documentation — Enabling security-scoped bookmark and URL access: https://developer.apple.com/documentation/professional-video-applications/enabling-security-scoped-bookmark-and-url-access
- GNOME GIO — `GFile` interface: https://docs.gtk.org/gio/iface.File.html
- GNOME GIO — Overview and asynchronous I/O: https://docs.gtk.org/gio/overview.html
- Microsoft Learn — File access permissions for Windows apps: https://learn.microsoft.com/en-us/windows/apps/develop/files/file-access-permissions
- ADR-0001: Native Platform Strategy.
- ADR-0002: Rust Shared Core.
- ADR-0003: FFI Integration.
- ADR-0004: Local Database.
- ADR-0006: Indexing Strategy.
- `MVP-Scope.md`.
- `database-design.md`.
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
