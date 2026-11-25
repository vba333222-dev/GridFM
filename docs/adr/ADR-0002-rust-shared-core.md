# ADR-0002: Rust Shared Core

| Field | Value |
|---|---|
| ADR ID | ADR-0002 |
| Title | Rust Shared Core |
| Product | GRID File Manager |
| Status | Proposed |
| Date | 2026-11-14 |
| Decision owners | Product Owner and Technical Lead |
| Related ADRs | ADR-0001 Native Platform Strategy; ADR-0003 FFI Integration; ADR-0004 Local Database; ADR-0005 File Provider Abstraction; ADR-0006 Indexing Strategy |
| Related documents | Product Blueprint; MVP-Scope.md; SRS.md; Technical Architecture; Database Design; Security Architecture; Platform-Support-Matrix.md; AGENTS.md |

> **Status note:** This ADR records the recommended direction for the Shared Core. It remains `Proposed` until the architecture is validated through a cross-platform PoC and approved by the designated decision owners. A coding agent must not treat this proposal as permission to implement every listed module immediately.

---

## 1. Context

GRID File Manager targets Windows, Linux, Android, and macOS. ADR-0001 recommends native UI applications for each platform while sharing domain behavior where practical.

Without a shared domain layer, four applications could gradually implement different rules for:
- file references and identity;
- operation state and partial failures;
- hashing and exact duplicate detection;
- metadata indexing and reconciliation;
- tags and workspace references;
- operation journal semantics;
- validation and error categorization.

That divergence would make behavior difficult to maintain and test. Security fixes and data-integrity fixes could also be implemented inconsistently.

A shared core is needed, but it must not become a lowest-common-denominator filesystem abstraction. Operating systems and storage providers differ in permission models, URI schemes, capabilities, file identity, atomicity, background execution, and support for operations such as move, rename, or trash.

The product also has a strict local-first requirement. Core local functionality must not require a login, network connection, or GRID Private Cloud. The local application must remain usable if all optional network services are unavailable.

Rust is being considered because it provides memory safety guarantees without a garbage collector, strong type modeling, predictable native compilation, and interoperability options for native applications. Those benefits do not remove the need for careful FFI design, OS-specific adapters, testing, or operational validation.

This ADR defines the responsibility and boundaries of the Rust Shared Core. It does not finalize the exact FFI mechanism, database schema, provider adapter contract, or indexing algorithm; those are addressed by related ADRs.

## 2. Decision drivers

The decision is guided by:

1. Consistent domain behavior across all target platforms.
2. Memory safety and reliable handling of untrusted file metadata and input.
3. Performance suitable for large files, large directories, hashing, and metadata processing.
4. A stable native-library integration path for C#, Kotlin, Swift, and Rust hosts.
5. Clear separation between portable domain rules and OS-specific file access.
6. Offline/local operation without cloud dependencies.
7. Testability without launching every native application for each domain test.
8. A modular structure that can grow without premature microservice or crate proliferation.
9. Explicit error, cancellation, progress, and partial-result semantics.
10. Maintainable contributor and coding-agent boundaries.

## 3. Options considered

### Option A — Implement all domain logic separately in each native application

**Advantages**
- No shared native library or FFI boundary.
- Each platform can use its most idiomatic language and APIs.
- Platform teams can move independently.

**Disadvantages**
- Domain rules are duplicated across four applications.
- Behavior can diverge over time.
- Security and correctness fixes must be repeated.
- Cross-platform test coverage becomes more expensive.
- Shared data models and sync behavior become harder to keep consistent.

**Assessment:** Not selected as the default strategy. Platform-specific code remains necessary, but common domain rules should not be independently reimplemented.

### Option B — Rust Shared Core with native platform adapters

**Advantages**
- Common domain behavior can be implemented and tested once.
- Rust provides memory-safety and type-system benefits for core logic.
- Rust can compile as a native library for the target platforms.
- Platform-specific APIs remain accessible through native adapters.
- The core can be tested independently of UI frameworks.
- Local domain behavior remains independent of cloud services.

**Disadvantages**
- FFI/JNI introduces ABI, ownership, threading, and error-mapping complexity.
- Cross-language debugging is more involved.
- Rust build and target configuration must be maintained for multiple platforms.
- Some platform-native functionality cannot or should not be moved into Rust.
- A shared core can become overly broad if boundaries are not enforced.

**Assessment:** Selected as the recommended direction, subject to PoC validation.

### Option C — Use Go as the shared core

**Advantages**
- Productive language for service and application logic.
- Strong standard library and concurrency model.
- Suitable for many backend and tooling workloads.

**Disadvantages**
- Native mobile and desktop integration needs careful packaging and runtime evaluation.
- Runtime and binary characteristics must be measured for each target.
- Native platform interop and lifecycle integration still require adapters.
- It does not eliminate the need for platform-specific code or cross-language boundaries.

**Assessment:** Not selected for the local native Shared Core. Go may still be evaluated for a future cloud service or backend component through a separate decision.

### Option D — Use C or C++ as the shared core

**Advantages**
- Mature native ABI and systems programming ecosystem.
- Broad platform availability.
- Existing libraries for file and media processing.

**Disadvantages**
- Greater manual memory-safety burden.
- Ownership and lifetime errors are easier to introduce.
- Maintaining safe interfaces and secure parser boundaries requires discipline.
- C++ ABI compatibility across toolchains can be difficult.

**Assessment:** Not selected as the primary Shared Core implementation language. A vetted native dependency may still use C/C++ internally when justified by a separate dependency and security review.

## 4. Decision

GRID File Manager will use **Rust as the primary implementation language for shared, platform-neutral domain logic and selected reusable local services**.

The Shared Core will be developed as a Rust workspace of focused libraries. The native applications will retain responsibility for OS interaction, UI, permissions, lifecycle, native file selection, and provider-specific capabilities.

The Shared Core is a library boundary, not a separate process and not a cloud service.

### 4.1 High-level responsibility split

| Concern | Rust Shared Core | Native application / platform adapter |
|---|---|---|
| Domain models and validation | Primary owner | Maps native inputs/outputs |
| File identity model | Shared provider-aware model | Supplies native/provider identity and access scope |
| File listing and access | Uses provider contracts where appropriate | Performs OS/provider API calls |
| File copy/move/rename/delete | Shared operation policy/state where safe | Executes platform/provider operations |
| OS permission prompts | No | Yes |
| Permission grant lifecycle | Consumes grant state/capability | Acquires, persists, renews, and detects revocation |
| SHA-256 implementation | Shared implementation | Supplies authorized readable stream/handle |
| Exact duplicate grouping | Shared domain logic | Supplies scan scope and accessible items |
| Index domain/reconciliation rules | Shared primitives and policy | Supplies watcher/provider events and scheduling |
| SQLite data access | Via local persistence boundary; exact design in ADR-0004 | Supplies database location/key lifecycle if platform-specific |
| Tags and workspace rules | Shared domain logic | Native presentation and user interaction |
| Operation journal semantics | Shared event/result model | Persists and presents according to approved local storage design |
| UI state and navigation | No | Yes |
| Native dialogs and file pickers | No | Yes |
| App lifecycle/background scheduling | No | Yes |
| Notifications and accessibility | No | Yes |
| OS credential store/Keychain/Keystore | No direct ownership | Yes, through a controlled key/credential interface |
| Cloud account/session | Not required for local core | Future app/cloud integration, only after separate approval |

### 4.2 Design principle: shared policy, native capability

The Rust Core may define what an operation means and what result states exist. It must not assume that every platform can perform the operation in the same way.

For example:
- The domain can define a `Move` operation and its possible outcomes.
- A native adapter determines whether a particular provider supports move, whether it requires copy-and-delete, and whether permission is available.
- The operation result must report the actual behavior and any partial completion.
- The UI must not claim atomic move or undo if the provider did not provide those guarantees.

The Shared Core must use provider-aware references rather than assuming that every file has a stable POSIX path.

### 4.3 Initial module boundaries

The following is a logical module map, not a requirement to create every crate on day one:

| Module / crate candidate | Responsibility | MVP timing |
|---|---|---|
| `grid-domain` | Domain types, validation, IDs, operation states, shared errors | Foundation |
| `grid-core` | Use cases/application orchestration and service contracts | Foundation |
| `grid-provider-contracts` | Provider-neutral interfaces and capability models | Foundation, coordinated with ADR-0005 |
| `grid-hash` | Streaming hash operations and hash result model | MVP 0.1 |
| `grid-duplicates` | Exact duplicate grouping and candidate review rules | MVP 0.2 |
| `grid-index` | Metadata index primitives and reconciliation support | MVP 0.2; detailed policy in ADR-0006 |
| `grid-workspace` | Tags, workspace, Project Bundle domain behavior | MVP 0.3 |
| `grid-journal` | Operation journal event/result model | MVP 0.1 |
| `grid-archive` | Archive safety policy and supported archive operations | MVP 0.1; dependency review required |
| `grid-preview` | Safe preview coordination and format dispatch | Limited MVP; detailed design in ADR-0007 |
| `grid-persistence` | Persistence boundary and local repository implementation | After ADR-0004 |
| `grid-ffi` | Narrow native ABI facade for non-Rust hosts | After ADR-0003 |

The first implementation should prefer a small number of cohesive crates. Do not create one crate per struct, utility, or trivial function. A module becomes a separate crate only when there is a clear boundary, separate testing value, dependency isolation, or reuse need.

### 4.4 What must not be inside the Shared Core

The following must remain outside the platform-neutral domain core unless a later ADR explicitly changes the boundary:

- WinUI, GTK, Jetpack Compose, SwiftUI, or AppKit views and view models;
- native file picker and permission prompt UI;
- Windows ACL dialogs or shell integration;
- Linux desktop portal and D-Bus user interaction;
- Android Activity, Service, WorkManager, SAF UI, and lifecycle ownership;
- macOS AppKit windowing and security-scoped bookmark acquisition;
- OS notifications, accessibility tree, and native menus;
- platform signing, notarization, installer, and store distribution logic;
- cloud login/session UX;
- any requirement to upload local files to perform a local operation.

### 4.5 No premature cloud coupling

The local Shared Core must not require:
- a GRID account;
- a tenant ID;
- network connectivity;
- a remote database;
- object storage;
- cloud sync workers;
- a remote feature flag service.

Future cloud features must be additive and separated by an explicit boundary. They must not make local browsing, local file operations, local hashing, local tags, or local workspaces depend on service availability.

## 5. Core contracts and behavior requirements

### 5.1 Domain types

Use explicit types for concepts that have different semantics. Avoid passing unvalidated strings and loosely structured maps through the core boundary.

Potential domain concepts include:
- `FileReference` or `ProviderObjectReference`;
- `ProviderId`;
- `OperationId`;
- `OperationKind`;
- `OperationStatus`;
- `OperationProgress`;
- `OperationResult`;
- `ProviderCapabilities`;
- `HashAlgorithm`;
- `HashResult`;
- `WorkspaceId`;
- `TagId`;
- `IndexScope`;
- `CoreError`.

Exact field definitions belong in implementation contracts and related ADRs.

### 5.2 Error model

Errors must be structured and actionable. At minimum, distinguish:

- invalid input;
- unsupported operation;
- permission denied;
- not found or stale reference;
- provider unavailable/offline;
- name or destination conflict;
- resource exhausted (for example, disk full);
- file locked/in use;
- I/O failure;
- cancelled;
- partial completion;
- internal failure.

Do not collapse all failures into a generic `false`, empty result, or success-with-warning state.

Error messages shown to users may be localized by the native UI. The Core should expose stable error categories and safe diagnostic context, not platform-specific UI strings as the only error representation.

### 5.3 Partial results

Operations over multiple items must be able to report item-level outcomes. A batch operation may have successful, failed, skipped, cancelled, and not-yet-started items.

The Core must not mark an entire batch successful merely because some items succeeded.

### 5.4 Cancellation and progress

Long-running operations need a defined cancellation and progress model. The Core must distinguish:
- cancellation requested;
- cancellation accepted;
- operation stopped;
- operation not cancellable at the current stage;
- partial result after cancellation.

Progress may be indeterminate where total work cannot be known. Do not fabricate percentage completion.

The exact callback, polling, or operation-handle mechanism is deferred to ADR-0003 and its PoC.

### 5.5 Threading and runtime boundaries

The Shared Core must not assume that it owns the native application's main/UI thread.

- No blocking disk or database work on a UI thread.
- The Core must document which APIs are blocking, asynchronous, or potentially long-running.
- Do not expose a Rust runtime type such as a Tokio `Handle` across the stable native ABI.
- Avoid requiring the host application to create or manage Rust runtime internals unless ADR-0003 explicitly chooses and validates that design.
- The Core must define safe shutdown and cancellation behavior for operations in progress.
- Callback and event delivery must not invoke UI work from an arbitrary Rust worker thread without a documented host-dispatch mechanism.

The exact executor/runtime arrangement remains open until the FFI PoC compares viable approaches.

## 6. Platform adapter model

Each native app provides platform services through narrow contracts.

Examples:
- `FileProvider` operations;
- permission/grant validation;
- provider capability discovery;
- file read stream or handle access;
- directory enumeration;
- change observation;
- trash/recycle-bin operation;
- app scheduler and background execution;
- secure credential/key access where required.

The Shared Core may request an operation using a provider contract. The platform adapter decides how to perform it with native OS APIs.

Provider adapters must preserve the identity and permission scope of the source object. A path string alone is insufficient when the platform uses a URI, security-scoped bookmark, or provider object ID.

This boundary is specified further in ADR-0005.

## 7. Build and distribution requirements

The Rust workspace must be buildable for the target platforms and architectures selected by the current Platform Support Matrix.

Build requirements:
- reproducible, documented target toolchains;
- locked dependency versions through the standard Rust lockfile workflow;
- explicit target triples and native toolchain prerequisites;
- CI build checks for each supported target;
- ABI/API compatibility checks for native consumers;
- release artifacts separated from development artifacts;
- symbol/debug information handled according to release policy;
- no private signing keys or credentials committed to the repository.

The exact target list, minimum OS versions, and release packaging decisions remain governed by the Platform Support Matrix and platform-specific release work.

## 8. Testing strategy

The Shared Core must be testable independently of native UI applications.

### 8.1 Unit tests

Cover:
- domain validation;
- file reference comparison rules;
- operation state transitions;
- error classification;
- hash result validation;
- duplicate grouping;
- workspace and tag rules;
- journal event sequencing;
- index metadata rules.

### 8.2 Contract tests

Use fake/in-memory providers to validate:
- supported and unsupported capabilities;
- permission denial and revocation;
- stale references;
- conflicts;
- partial batch outcomes;
- cancellation behavior;
- provider unavailable state;
- inconsistent or incomplete metadata.

Fake providers are for deterministic domain testing. They do not replace tests against real OS providers.

### 8.3 Integration and platform tests

Run selected operations against temporary test locations on each OS:
- browse and enumerate;
- stream read and hash;
- copy/move/rename where supported;
- permission and file-lock failures;
- provider removal/offline;
- Unicode and unusual names;
- large files and large directory listings;
- process shutdown and restart;
- native bridge ownership/threading behavior.

### 8.4 Fuzzing and robustness

Where appropriate, fuzz parsers and boundary inputs, especially:
- path and URI normalization;
- archive entries and extraction paths;
- metadata decoders;
- FFI input lengths and encodings;
- operation-state transitions.

Do not fuzz against a user's real filesystem or personal data.

## 9. Security considerations

- Rust memory safety does not automatically make the whole product secure.
- Any `unsafe` code must be minimal, reviewed, justified, and covered by tests.
- FFI/JNI boundaries are security-sensitive and must validate lengths, encodings, handles, and lifetimes.
- Untrusted file metadata and parser input must be treated as hostile.
- File operations must revalidate access and target identity near the time of execution.
- The Core must not bypass platform permissions.
- Errors and logs must not reveal file contents, credentials, keys, or unnecessary personal paths.
- Cryptographic functions must use vetted libraries; no custom cryptography.
- The Core must not make claims of secure erase, universal recovery, or universal undo.
- Dependency/license and vulnerability review is required before adopting native libraries.

## 10. Consequences

### 10.1 Positive consequences

- Shared domain behavior can be tested once and reused.
- Cross-platform consistency improves for operation semantics and metadata rules.
- Rust provides a strong foundation for safe native code.
- Platform-specific integrations remain explicit and testable.
- Local operation remains independent of cloud services.
- Future features can reuse established domain contracts without forcing identical UI.

### 10.2 Negative consequences and trade-offs

- FFI/JNI integration adds engineering complexity.
- Rust toolchains and native dependencies must be maintained across operating systems and architectures.
- Cross-language memory ownership, threading, cancellation, and error mapping require careful design.
- Some features will still require separate native implementations.
- A shared core can become a bottleneck if too much platform-specific behavior is pushed into it.
- Debugging across native and Rust components requires suitable tooling and test discipline.

These trade-offs are accepted provisionally, subject to the PoC demonstrating a maintainable integration path.

## 11. Validation plan

### 11.1 Minimum Rust Shared Core PoC

Implement a deliberately small vertical slice:

1. A Rust library exposes a minimal stable operation contract.
2. The Linux native app calls the library directly.
3. A Windows C# test host calls it through the candidate C ABI/P/Invoke path.
4. An Android Kotlin test host calls it through the candidate JNI path.
5. A macOS Swift test host calls it through the candidate C ABI/Swift path.
6. The operation validates structured input and returns a structured result.
7. The operation performs a streaming SHA-256 calculation over a test file supplied through a platform-authorized access mechanism.
8. Progress and cancellation are exercised where the chosen bridge can support them.
9. Permission denial, invalid handle/reference, empty file, large file, file mutation during processing, and host shutdown are tested.
10. Build, test, and packaging steps are documented and repeatable.

This PoC is not a complete file manager and must not expand into indexing, cloud, preview, or UI feature work.

### 11.2 Decision acceptance criteria

This ADR may move to `Accepted` when:

- the Product Owner and Technical Lead approve the Rust Shared Core responsibility boundary;
- the PoC demonstrates viable compilation and invocation for the required platform targets;
- the Core does not require broad filesystem permissions or cloud access;
- memory usage for the streaming hash test is bounded and measured;
- error and operation result contracts are understandable to each host language;
- ownership, threading, cancellation, and shutdown risks have documented resolutions or accepted limitations;
- the proposed crate/module boundaries are reviewed against actual MVP requirements;
- maintainability and staffing implications are accepted.

If a platform integration is not viable, the team must document a platform-specific exception or revisit the ADR rather than pretending the same integration works everywhere.

## 12. Implementation rules for coding agents

While this ADR is `Proposed`:

- Treat Rust Shared Core as the recommended direction for PoC.
- Do not generate all proposed crates at once.
- Do not move native permission acquisition, UI, or lifecycle control into Rust.
- Do not expose Rust internal structs or runtime types directly across native boundaries.
- Do not create a universal path-only file abstraction.
- Do not add cloud dependencies to local use cases.
- Do not introduce AI/LLM/model dependencies; AI is excluded from MVP.
- Do not mark the ADR `Accepted` or amend the decision automatically.
- Record PoC evidence and unresolved risks before proposing acceptance.

After acceptance:

- Keep domain logic free from UI framework dependencies.
- Keep provider-specific behavior in platform adapters.
- Keep public native interfaces narrow, explicit, and versioned.
- Add a test for each new operation state and error category.
- Create a new ADR when a change materially alters this boundary.

## 13. Revisit conditions

Revisit this ADR if:
- PoC results show that Rust cannot be integrated reliably on one or more target platforms;
- FFI/JNI complexity is disproportionate to the expected reuse;
- the Shared Core becomes a bottleneck for platform-native capabilities;
- a required third-party SDK forces a different core boundary;
- performance or memory benchmarks fail required product goals;
- the product adds a platform that materially changes the architecture;
- the team decides to use a different implementation language for a defined service or subsystem.

A change must be recorded in a new ADR that supersedes this one. Historical rationale must not be silently rewritten.

## 14. References

- ADR-0001: Native Platform Strategy.
- ADR-0003: FFI Integration.
- ADR-0004: Local Database.
- ADR-0005: File Provider Abstraction.
- ADR-0006: Indexing Strategy.
- GRID File Manager Product Blueprint.
- `MVP-Scope.md`.
- `SRS.md`.
- Technical Architecture.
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
| Platform Engineering Review | TBD | Pending | TBD |
