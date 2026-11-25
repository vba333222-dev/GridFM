# ADR-0001: Native Platform Strategy

| Field | Value |
|---|---|
| ADR ID | ADR-0001 |
| Title | Native Platform Strategy |
| Product | GRID File Manager |
| Status | Proposed |
| Date | 2026-11-14 |
| Decision owners | Product Owner and Technical Lead |
| Related ADRs | ADR-0002 Rust Shared Core; ADR-0003 FFI Integration; ADR-0005 File Provider Abstraction |
| Related documents | Product Blueprint; MVP-Scope.md; SRS.md; Technical Architecture; Platform-Support-Matrix.md; design-system.md; AGENTS.md |

> **Status note:** This ADR records the recommended architectural direction. It becomes an accepted project decision only after review and approval by the designated decision owners. A coding agent must not treat a `Proposed` ADR as permission to make irreversible implementation choices.

---

## 1. Context

GRID File Manager targets four operating-system families:

- Windows desktop
- Linux desktop
- Android
- macOS desktop

Although the product should offer a recognizable GRID identity and consistent domain behavior, these platforms have materially different application models, UI conventions, file-access permissions, lifecycle rules, packaging requirements, accessibility APIs, and system integrations.

A file manager is particularly dependent on its host operating system. Users expect it to interact correctly with native file pickers, storage providers, permission prompts, window management, keyboard behavior, background execution, trash/recycle-bin facilities, and accessibility tools.

The product also requires a shared domain layer so that core rules—such as file identity, hashing, duplicate grouping, workspace references, indexing metadata, and operation journaling—do not drift across separate implementations.

The architecture must therefore resolve two competing needs:

1. **Platform fidelity:** each application should behave like a well-designed application for its operating system.
2. **Cross-platform consistency:** shared domain rules and data contracts should remain consistent across the product.

The strategy must also avoid creating an implementation dependency between the local file-management experience and GRID Private Cloud. Local core functionality must work without an account or network connection.

## 2. Decision drivers

The following criteria guide the decision, in descending order of importance:

1. Correct interaction with each platform's file-access and permission model.
2. Reliability and data integrity during file operations.
3. Native accessibility, keyboard, window, lifecycle, and system integration.
4. Ability to reuse domain logic without forcing a single UI framework.
5. Long-term maintainability and clear ownership of platform-specific code.
6. Offline-first operation and independence from cloud services.
7. Security boundaries that can be tested at native OS integration points.
8. Suitable user experience on both desktop and mobile form factors.
9. Build, packaging, signing, and distribution feasibility.
10. Team capacity and the cost of maintaining several native applications.

## 3. Options considered

### Option A — One cross-platform UI framework for all platforms

Examples include Flutter, Qt, or another shared UI framework.

**Advantages**
- A larger portion of the UI can be shared.
- A single primary UI toolchain may simplify some development workflows.
- Shared visual components can reduce certain forms of UI duplication.
- Initial prototyping may be faster for a team already experienced with the selected framework.

**Disadvantages**
- Native file-management behavior still requires platform-specific integration.
- Desktop and mobile interaction patterns differ significantly.
- Some OS capabilities may require custom plugins or platform channels.
- A common UI abstraction can hide important differences in permissions, provider capabilities, and application lifecycle.
- The product may need substantial customization to avoid feeling foreign on each OS.
- A plugin or framework limitation can affect several platforms simultaneously.

**Assessment:** Not selected as the default product strategy. This option may be reconsidered only through a new ADR supported by a clear reduction in total lifecycle cost without unacceptable loss of platform fidelity or access to OS capabilities.

### Option B — Separate native UI applications with a shared domain core

Each operating system uses its normal application UI technology. Domain logic and selected cross-platform services are shared through a Rust Shared Core and stable contracts.

**Advantages**
- Better alignment with platform conventions and accessibility APIs.
- Native access to file pickers, storage permissions, lifecycle, and system services.
- Platform-specific behavior can be implemented without forcing it into a lowest-common-denominator abstraction.
- Shared domain logic reduces duplicated business rules.
- UI and platform adapters can evolve independently from the core domain.
- A failure in a platform-specific UI component is less likely to require redesigning all clients.

**Disadvantages**
- Four native clients require more engineering and QA effort.
- Some UI functionality must be implemented and tested more than once.
- Shared Core integration adds FFI/JNI boundary complexity.
- Release timing and feature parity may differ by platform.
- The team needs clear API contracts and ownership to prevent divergent behavior.

**Assessment:** Selected as the recommended direction.

### Option C — Separate, fully independent native applications

Each platform implements its own UI, domain rules, persistence, and file-management logic without a shared domain core.

**Advantages**
- Each application can be optimized independently for its operating system.
- No cross-language boundary is required for shared domain behavior.

**Disadvantages**
- Core rules may diverge across platforms.
- Bug fixes and security changes must be replicated.
- Data model and behavior consistency become harder to maintain.
- More duplicate implementation and testing effort is expected.

**Assessment:** Not selected. Native UI is desirable, but duplicating the domain layer is not.

## 4. Decision

GRID File Manager will use a **native-first, shared-domain architecture**.

Each target operating system will have its own native UI application and platform adapter. Cross-platform domain behavior will be shared through the Rust Shared Core where doing so is technically justified.

The recommended application stacks are:

| Platform | Native application/UI stack | Main platform integration responsibilities |
|---|---|---|
| Windows desktop | C# with WinUI 3, Windows SDK, and appropriate Win32/Windows APIs | Windows file access, ACL-aware operations, shell integration, windowing, packaging, signing |
| Linux desktop | Rust with GTK4 and Libadwaita, plus GLib/GIO and D-Bus where needed | GIO/provider integration, portals, desktop environment behavior, filesystem and mount handling, packaging |
| Android | Kotlin with Jetpack Compose | Storage Access Framework, MediaStore where appropriate, Android lifecycle, WorkManager/foreground work where appropriate, Keystore |
| macOS desktop | SwiftUI with AppKit where needed | FileManager, security-scoped bookmarks, sandbox entitlements, Keychain, FSEvents, signing and notarization |

The Rust Shared Core strategy is defined separately in ADR-0002. The cross-language boundary strategy is defined separately in ADR-0003.

### 4.1 Native application responsibilities

Each native application owns:

- app lifecycle and window/navigation behavior;
- native menus, dialogs, file pickers, and system integration;
- OS permission acquisition, persistence, and revocation handling;
- platform-specific file provider adapters;
- native accessibility and input behavior;
- platform-specific packaging, signing, and update integration;
- translation of native errors and capabilities into stable application contracts.

### 4.2 Shared domain responsibilities

The shared domain layer may own:

- stable domain models and validation rules;
- provider-aware file references;
- hashing and exact-duplicate grouping logic;
- indexing and reconciliation primitives;
- workspace and tag domain behavior;
- operation journal semantics;
- shared error categories and operation state models;
- other logic proven to be independent of a particular UI toolkit or OS API.

The Shared Core must not assume that a file is always represented by a conventional filesystem path. Platform adapters must preserve URI, bookmark, provider object ID, permission scope, or other platform-specific identity where required.

### 4.3 Platform-specific behavior is allowed

The applications are expected to differ where the operating system requires it.

Examples:
- Desktop applications may offer tabs and dual-pane layouts.
- Android will use mobile navigation, selection mode, and contextual actions rather than copying desktop window behavior.
- Background operation progress and cancellation may differ according to OS lifecycle restrictions.
- Trash/recycle-bin support may vary by provider.
- File operation availability may change according to permission grants and provider capabilities.

The product must aim for consistent user intent and data-integrity guarantees, not identical controls or identical implementation on every platform.

## 5. Architectural boundaries

The high-level dependency direction is:

```text
┌──────────────────────┐  ┌──────────────────────┐
│ Windows Native App   │  │ Linux Native App     │
│ C# / WinUI 3         │  │ Rust / GTK4          │
└──────────┬───────────┘  └──────────┬───────────┘
           │                         │
           │ Native adapter          │ Native adapter
           ▼                         ▼
┌───────────────────────────────────────────────┐
│             Shared Domain Contracts           │
└───────────────────────┬───────────────────────┘
                        │
                        ▼
┌───────────────────────────────────────────────┐
│              Rust Shared Core                 │
│ Domain logic, hashing, index primitives,      │
│ workspace rules, journal, shared validation  │
└───────────────────────▲───────────────────────┘
                        │
           ┌────────────┴────────────┐
           │                         │
┌──────────┴───────────┐  ┌──────────┴───────────┐
│ Android Native App   │  │ macOS Native App     │
│ Kotlin / Compose     │  │ SwiftUI / AppKit     │
└──────────────────────┘  └──────────────────────┘
```

The diagram is conceptual. The actual boundary and transport mechanism for each platform must follow ADR-0003 and be validated with a working PoC.

The following rules apply:

1. A UI module must not access another platform's UI framework.
2. Shared domain logic must not import WinUI, GTK, Jetpack Compose, SwiftUI, AppKit, or OS-specific UI types.
3. Native adapters must not silently change domain semantics.
4. Platform APIs may be used directly when their behavior cannot be represented safely by a generic abstraction.
5. No platform may bypass its permission model to create feature parity.
6. Cloud services must not be required for local browsing, basic file operations, local metadata, or local workspaces.
7. A shared implementation is preferred only when it preserves the semantics and security guarantees of each platform.

## 6. Consequences

### 6.1 Positive consequences

- GRID can provide a more natural experience on each operating system.
- File access and permission handling remain close to the relevant OS APIs.
- Shared domain rules can be maintained centrally.
- Platform-specific limitations can be surfaced honestly to users.
- Local-first functionality can remain independent of cloud availability.
- Each platform can be released when its own quality gates are satisfied.

### 6.2 Negative consequences and trade-offs

- The project must maintain four native application implementations.
- UI components and interaction tests will be duplicated where platform behavior differs.
- Cross-language integration requires careful ownership, error, threading, and versioning contracts.
- The team must maintain platform-specific build and release pipelines.
- Feature parity may not be simultaneous.
- Early development may be slower than a single-framework prototype.

These costs are accepted because GRID File Manager is a system utility whose quality depends heavily on operating-system integration.

## 7. Security and privacy considerations

- The native application is responsible for obtaining and respecting OS permissions.
- The Shared Core receives only the access handles, URIs, paths, or capabilities that the adapter is authorized to provide.
- The Shared Core must not attempt to elevate privileges or bypass sandbox restrictions.
- Permission revocation must be treated as a normal runtime condition.
- Logs must not expose private file contents, credentials, tokens, encryption keys, or unnecessary personal paths.
- Native file pickers and provider integrations must be preferred over broad storage access where appropriate.
- Platform packaging must preserve required sandbox, signing, and entitlement controls.
- A native application must not silently upload local files or metadata to GRID services.

## 8. Performance and reliability considerations

- Long-running work must not block the UI thread.
- File hashing and copy-related processing must use streaming or bounded-memory approaches.
- UI progress and cancellation semantics must reflect what the underlying OS/provider can actually support.
- The application must distinguish completed, failed, skipped, cancelled, and partially completed operations.
- Native app lifecycle events must not cause the Shared Core to report unfinished operations as successful.
- The UI should remain responsive when a large folder is listed or indexing is active.
- Shared Core calls should use coarse-grained operations where practical rather than excessive per-item FFI calls.

## 9. Validation plan

This ADR is not considered fully validated by selecting frameworks on paper. Before broad feature implementation, the team must complete a thin vertical-slice PoC on every target platform.

### 9.1 Required PoC slice

Each PoC should demonstrate:

1. A native application launches using the proposed UI stack.
2. The user selects or grants access to a permitted test location using the platform-appropriate mechanism.
3. The application lists test files and folders.
4. The application displays basic file metadata without assuming unavailable fields.
5. The application invokes the Rust Shared Core for a small deterministic operation, once the ADR-0002/0003 PoC boundary is available.
6. A representative file operation or streaming hash completes without blocking the UI.
7. Permission denial and permission revocation are handled without a crash or permission bypass.
8. A package/build artifact can be created through an automated or repeatable process.

### 9.2 Platform-specific validation

| Platform | Minimum PoC evidence |
|---|---|
| Windows | WinUI application, file picker/access, permission/ACL error handling, native build/package, proposed Rust interop path |
| Linux | GTK4/Libadwaita application, GIO/portal access, URI-aware handling, filesystem event/reconciliation experiment, package build |
| Android | Compose application, SAF grant and persisted access, grant revocation handling, lifecycle-aware operation, JNI experiment |
| macOS | SwiftUI/AppKit application, security-scoped bookmark lifecycle, sandbox access, stale bookmark handling, signing experiment |

### 9.3 Exit criteria

The strategy may move from `Proposed` to `Accepted` when:

- all four platform PoC owners confirm the proposed stack can meet the MVP's basic workflows;
- no unresolved blocker invalidates the platform permission model;
- the Shared Core boundary is viable or a documented platform-specific exception is approved;
- build and packaging feasibility is demonstrated;
- estimated maintenance and QA capacity are accepted by the Product Owner;
- the decision owners approve the final support tiers and release sequencing.

A platform may be marked experimental or deferred if its PoC fails. The product must not claim full support solely because a sample application compiles.

## 10. Implementation rules for coding agents

Until this ADR is accepted:

- Treat the listed native stacks as the proposed baseline for PoC, not as fully validated production choices.
- Do not create a complete application for all four platforms in one large implementation step.
- Do not introduce a universal cross-platform UI framework without a new ADR and approval.
- Do not move OS permission handling into the Shared Core.
- Do not force Android into desktop interaction patterns.
- Do not claim feature parity where the OS/provider does not support the same operation.
- Do not change this decision or its status automatically. Propose changes with evidence.

After acceptance:

- Keep each native app in its platform-owned module.
- Keep platform-neutral domain behavior in the Shared Core when practical.
- Add platform-specific exceptions explicitly and test them.
- Update the Platform Support Matrix when support status or capability behavior changes.

## 11. Revisit conditions

Revisit this ADR if one or more of the following occurs:

- a selected framework loses required platform support or becomes unsuitable;
- the native application strategy creates an unsustainable maintenance burden;
- a new platform is added;
- a major OS permission or application model change invalidates the current adapter design;
- PoC results show that the proposed UI stack cannot support a required MVP workflow;
- a shared UI alternative demonstrates materially lower lifecycle cost without compromising platform integration, accessibility, security, or user experience.

Any change must be recorded in a new ADR that supersedes this one. Do not rewrite historical decisions to make it appear that a different decision was made originally.

## 12. References

- GRID File Manager Product Blueprint.
- `MVP-Scope.md`.
- `SRS.md`.
- Technical Architecture.
- `Platform-Support-Matrix.md`.
- `Security-Architecture.md`.
- `AGENTS.md`.
- ADR-0002: Rust Shared Core.
- ADR-0003: FFI Integration.
- ADR-0005: File Provider Abstraction.

---

## Approval

| Role | Name | Decision | Date |
|---|---|---|---|
| Product Owner | TBD | Pending | TBD |
| Technical Lead | TBD | Pending | TBD |
| Platform Engineering Review | TBD | Pending | TBD |
