---
name: grid-database-engineering
description: Use when designing, reviewing, implementing, or testing GRID local SQLite schema, migrations, repositories, durable metadata, indexing persistence, or database recovery. Do not use for unrelated database tasks.
---

# GRID Database Engineering

Use this skill for GRID database work. Protect user-created metadata, preserve data integrity, and prevent proposed schema decisions from being treated as final before validation.

## 1. Required Context

Read only the relevant sections needed for the task:

- `AGENTS.md` — data, security, repository, and language requirements.
- `docs/architecture/database-design.md` — schema proposal and data-domain definitions.
- `docs/architecture/Architecture.md` — persistence ownership and module boundaries.
- `docs/product/SRS.md` and `docs/product/MVP-Scope.md` — requirements and release priority.
- `docs/architecture/Security-Architecture.md` — database and metadata security.
- `docs/development/Testing-Strategy.md` — database test coverage.
- `docs/adr/ADR-0004-local-database.md` — local database decision and validation gates.
- `docs/adr/ADR-0005-file-provider-abstraction.md` — provider-aware identity and access grants.
- `docs/adr/ADR-0006-indexing-strategy.md` — rebuildable index and reconciliation.
- `docs/adr/ADR-0008-crypto-strategy.md` — key storage and MVP crypto scope.

If a referenced document is absent, report it. Do not invent its contents. `Proposed` ADRs are not accepted decisions.

## 2. Scope and Decision Guardrails

- SQLite is the proposed local persistence baseline. `rusqlite` is a candidate to evaluate, not an approved binding decision.
- The local database is device/profile-local. Do not place its live file in a network filesystem, shared folder, or cloud-synced directory.
- The filesystem/provider remains the source of truth for current file existence and content. The index is an observation/cache, not proof that a file exists or remains accessible.
- Local MVP operation must not depend on GRID Private Cloud.
- Do not add cloud schema, tenant services, billing tables, or AI/embedding tables to the local MVP without explicit scope approval.
- Do not introduce a local database server for MVP without an approved ADR.
- Do not freeze schema or select dependencies merely because a quick PoC compiles.

## 3. Data Classification and Critical Integrity Gate

Classify every table/column as one of:

1. **Durable user/application data:** user intent or history that must survive index rebuilds. Examples: tags, tag assignments, workspaces, workspace references/snapshots, notes/checklists when in scope, structured preferences, and durable operation history subject to retention.
2. **Rebuildable observations/index data:** discovered file metadata, scan checkpoints, watcher cursors, duplicate candidates, derived aggregates, and search acceleration structures.
3. **Sensitive data:** credentials, tokens, raw cryptographic keys, private keys, and sensitive metadata. Require an explicit storage/security design; secrets do not belong in ordinary SQLite fields.
4. **Derived cache:** previews/thumbnails with explicit size, expiry, invalidation, and clearing policies.

Never classify all local database data as disposable. Never treat an observed file row as permanent identity or authority over the underlying provider.

### Known high-risk schema issue — verify before implementation

A prior GRID consistency review identified this risk: `file_tags.file_entry_id` referencing rebuildable `file_entries` with `ON DELETE CASCADE` can erase tag assignments when index rows are deleted for rebuild. Verify whether the current repository design has resolved it. Do not assume it has.

Before implementing tag/workspace relations, establish that durable assignments do not depend on disposable index rows. A durable file-reference anchor separate from transient observations is one possible direction, not an approved schema to implement automatically. Present the options, migration impact, relinking behavior, and failure cases; obtain approval before freezing or destructively migrating the schema.

Workspace references should preserve enough provider-aware reference and display snapshots to represent missing, offline, revoked, stale, or relink-required items without deleting original files.

## 4. Schema Design Rules

For each schema change:

- State the requirement and data ownership class.
- Identify PKs, FKs, uniqueness, nullability, defaults, CHECK constraints, and delete/update actions.
- Define cardinality, lifecycle, and failure states.
- Explain stale references, missing providers, permission revocation, and index rebuild behavior.
- Use provider-aware references. A filesystem path is not a universal or permanent identity.
- Separate file references from OS/provider access grants; a reference does not prove current permission.
- Use JSON only for genuinely variable/provider-specific payloads with a documented validation contract.
- Store timestamps consistently as UTC and distinguish provider-observed times from GRID record times.
- Define units and bounds explicitly (for example, non-negative byte counts).
- Use stable status values and document their transitions.
- Add indexes based on measured query patterns, not speculation.
- Do not put ordinary file contents or large binary payloads in metadata tables.
- Do not store credentials, tokens, or raw keys in SQLite.

A fingerprint must record its algorithm, digest, size-at-hash, computation time, and freshness/verification state. Invalidate stale fingerprints and recompute before sensitive decisions. Filename, extension, or size alone never proves an exact duplicate.

## 5. SQLite Operational Rules

Follow ADR-0004's proposed validation direction; do not call it production-validated until its acceptance gates pass.

- Resolve the database location through the native app's private application-data directory. Do not hardcode one OS path in shared domain logic.
- Enable foreign-key enforcement on every connection and verify it in tests.
- Use prepared/parameterized statements; never concatenate untrusted values into SQL.
- Use explicit transactions for related multi-row changes.
- Keep write transactions short. Never perform file I/O, parsing, network calls, or UI work while holding a write transaction.
- Design for SQLite's single-writer behavior. Serialize writes or prove another approach correct; use bounded busy handling and retries.
- Evaluate WAL on supported local filesystems. Never use WAL to share a live database over a network filesystem.
- `synchronous=FULL` is the ADR's initial recommendation for durable data, subject to benchmark and approval. Do not silently weaken durability for user-authored metadata.
- Never manually delete `-wal` or `-shm` while the database may be open.
- Never copy only the main `.db` file during active WAL use and call it a consistent backup.
- Use a documented SQLite-consistent backup method (such as Online Backup API) or a coordinated offline procedure.
- Do not run `VACUUM`, `ANALYZE`, or checkpoint maintenance indiscriminately at launch.

## 6. Migration Governance

Every migration must be ordered, versioned, deterministic, reviewable, and tested.

Before writing one:
1. Inspect the current schema and migration mechanism.
2. Identify supported source schema versions.
3. Identify affected durable and rebuildable data.
4. Describe transformation, constraints, failure behavior, and recovery.
5. Classify the change as additive, data-transforming, or destructive.
6. Identify backup requirements and a recovery path.
7. Add tests for a fresh database and supported upgrade paths.

Rules:

- Do not edit an already released migration; add a new one.
- Use one authoritative schema-versioning strategy (`PRAGMA user_version`, a migration ledger, or a documented combination).
- If checksums are used, test modification detection.
- Migrations must fail safely and preserve the original database on failure.
- Never reset, drop, truncate, or silently replace a user's database for convenience.
- Destructive migration requires explicit approval, realistic data tests, backup/snapshot, and documented recovery.
- Do not claim rollback is possible unless it is actually supported.
- Never run migration tests against real user data.

## 7. Required Tests

Test invariants, not only successful inserts.

**Schema/migration:** fresh schema; upgrades from supported versions; interrupted migration; failed migration preserving durable data; FK enforcement on every connection; unique/CHECK/partial-index behavior; version/checksum handling.

**Data lifecycle:** index rebuild does not erase durable tags/workspaces; references survive rebuild and represent missing/offline/denied/stale states; relinking targets the correct object; deleting tags/workspaces never deletes source files; permission revocation is not deletion; duplicate-reference handling is deterministic.

**Runtime/recovery:** concurrent reads and serialized writes; busy/locked and bounded retry; process termination during a transaction; WAL growth/checkpoint; low disk space; read-only/inaccessible DB; I/O failure; consistent backup/restore to a separate DB; corruption diagnosis on a copy; Unicode/long names; large-result pagination.

Use temporary databases and deterministic fixtures. Never test destructive migrations on real user data.

## 8. Performance and Diagnostics

- Use bounded result sets and pagination.
- Use batch transactions for index ingestion.
- Keep transactions short and memory bounded.
- Benchmark representative workloads before tuning pragmas or adding indexes.
- Measure DB and WAL growth under realistic scans.
- Return stable internal error categories; do not expose raw SQL errors or sensitive paths to end users.
- Do not log SQL parameters containing paths, filenames, tags, credentials, or other sensitive metadata without an approved need.

## 9. Workflow and Approval

For non-trivial work: inspect docs/ADRs/schema/migrations/tests; model ownership, lifecycle, invariants, and failures; explain material schema alternatives; implement the smallest complete change; run focused migration/integrity tests; report migration version, exact commands/results, limitations, and recovery implications.

Do not ask approval for routine, non-destructive implementation details. Obtain approval when changing durable data semantics, deleting/transforming existing user data, changing public contracts, or resolving an unresolved architecture conflict.

## 10. Explicit Non-Goals

Do not add Vault, E2EE, SQLCipher, custom crypto, or cloud database as incidental MVP database work. Do not claim SQLite encryption because a device may use full-disk encryption. Do not implement full-text/OCR/semantic indexing outside approved scope. Do not promise universal recovery or secure deletion. Never mark ADRs `Accepted` automatically.

A passing `cargo test` or successful migration on an empty database alone does not prove database correctness.
'''

cat > /mnt/data/GRID_Custom_Skills/.claude/skills/grid-native-ui-ux/SKILL.md <<'EOF'
---
name: grid-native-ui-ux
description: Use when planning, implementing, reviewing, or polishing GRID native screens, components, navigation, visual design, accessibility, interaction states, or user-facing UI copy. Follow the existing GRID Design System; do not invent a new visual direction.
---

# GRID Native UI/UX Engineering

Build a coherent, polished, native-feeling GRID interface. The goal is a professional file-management utility, not a generic dashboard or visual showcase.

## 1. Required Context

Read only relevant sections:

- `AGENTS.md` — especially the English-only application language policy.
- `.claude/rules/ui-ux.md` — existing path-scoped rule.
- `docs/design/design-system.md` — authoritative visual/interaction baseline.
- `docs/product/SRS.md` and `docs/product/MVP-Scope.md` — requirements and priority.
- `docs/development/Platform-Support-Matrix.md` — platform behavior.
- `docs/development/Testing-Strategy.md` — accessibility and UX verification.

Read relevant screen-pattern, component, state, platform, and Design QA sections. Do not reload the full Design System when relevant sections are already available and unchanged.

## 2. Authority and Change Control

- `docs/design/design-system.md` is the visual source of truth.
- Its current status is `Proposed visual and interaction baseline`; use it as the working baseline, but do not silently change its primary tokens or rules.
- Preserve the brand palette, 60/20/10/10 identity allocation, semantic pastel meanings, type scale, spacing/radius scale, and information architecture unless the user approves a design-system revision.
- If SRS, platform behavior, and Design System conflict, report the precise conflict and propose a resolution.
- Do not create a second design system, duplicate token catalogue, or arbitrary one-off visual rules.

## 3. GRID Visual Direction

The direction is **Modern Utility Workspace**. GRID should feel confident, precise, practical, refined, calm, and technical without being intimidating. Prioritize files, folders, metadata, locations, operations, and status clarity.

Preserve the brand anchors:

- Storm Grey: `#5A6068`
- Matte Black: `#1C1D20`
- Safety Orange: `#FF5F00`
- Muted pastel support palette as defined in the Design System.

Use semantic tokens and native resource mechanisms rather than scattering hard-coded colors. Orange is a deliberate accent, not a blanket surface or universal status color. Follow documented orange/foreground pairings; do not use white text on `#FF5F00`.

## 4. Anti-AI-Slop Craft Rules

Avoid:

- decorative gradient meshes, aurora backgrounds, neon, glow, particles, sparkles, or cyberpunk effects;
- glassmorphism or blur as a default treatment;
- oversized hero headings or empty marketing sections inside utility workflows;
- large cards for every content group;
- repeated floating panels and stacked shadows;
- excessive rounded pills or oversized controls without platform justification;
- rainbow file icons or decorative emoji;
- gratuitous animation, permanent shimmer, pulsing, or fake progress;
- arbitrary statistics, sample data, placeholder controls, or unimplemented features.

Visual quality comes from alignment, proportion, spacing, typography, contrast, consistent iconography, meaningful hierarchy, and precise interaction details. Do not copy another product's proprietary interface pixel-for-pixel.

## 5. Native-First Platform Adaptation

GRID shares a brand system, not one identical layout on every OS.

- **Windows:** C# / WinUI 3 and Windows interaction conventions; respect title bars, menus, keyboard behavior, focus, dialogs, and resizing.
- **Linux:** GTK4 / Libadwaita and appropriate GIO/GLib/desktop portal behavior; do not impose Windows chrome.
- **Android:** Kotlin / Jetpack Compose, SAF, native back/navigation behavior, touch targets, system bars, and adaptive layouts. Do not compress a desktop sidebar, tabs, or dual-pane onto a phone.
- **macOS:** SwiftUI/AppKit conventions, standard window controls, toolbar/menu behavior, keyboard shortcuts, split views, and resizable windows.

Do not simulate native controls without a concrete requirement. Preserve accessibility APIs. A shared token may map to different native controls on each platform.

## 6. Information Architecture and Layout

Design around actual workflows: locate, navigate, select, inspect, compare, organize, copy, move, rename, preview, and review results.

- Keep current location and selection clear.
- Give main file content the largest usable area.
- Use the sidebar for meaningful top-level destinations.
- Keep the inspector optional and avoid crowding the workspace.
- Prefer list/details for ordinary file collections; use grids when visual content benefits from them.
- Use progressive disclosure for infrequent actions.
- Adapt to available window size, not device labels alone.
- Do not add panels, cards, toolbars, or navigation destinations only for visual completeness.
- Preserve selection, scroll position, active pane/tab, and location after operations where practical.

Follow the Design System's spacing, density, row-height, radius, border, elevation, typography, and icon guidance. Do not invent new scales.

## 7. Interaction and State Completeness

Implement applicable states: default, hover (where supported), focus-visible, pressed, selected, disabled, loading/busy, empty/no results, error/invalid, permission required/revoked, offline/unavailable, partial success, and cancelled.

For file operations:
- show source, destination, affected count, conflicts, and estimated size where available;
- distinguish copy from move;
- never silently overwrite;
- communicate per-item success, failure, and skipped results;
- show truthful progress and cancellation behavior;
- offer undo only when the underlying operation can genuinely be reversed;
- do not show completion before the operation and required verification finish.

Do not create dead buttons, fake controls, hidden destructive behavior, or state changes without meaningful feedback.

## 8. English UI Copy and Content Design

GRID MVP is English-only. GRID-owned strings must use natural, concise, professional English: navigation, menus, buttons, dialogs, settings, onboarding, empty/loading/error/permission states, progress, notifications, accessibility labels, and tooltips.

Writing rules:

- Use specific, action-oriented labels and sentence case.
- Explain what happened, what was affected, and what the user can do next.
- Avoid canned phrases such as “Oops!”, “You're all set!”, “Unlock the magic”, “Sit back and relax”, or vague “Something went wrong” when the cause is known.
- Do not put marketing slogans in routine utility workflows.
- Do not invent success messages, progress percentages, metadata, or unsupported capabilities.
- Do not expose stack traces, internal IDs, or raw technical errors to ordinary users.
- Preserve user-provided filenames, paths, tags, and file contents exactly; never translate user data.
- Keep application strings outside domain logic. Use stable resource keys and each platform's native resource mechanism.
- OS-owned permission dialogs, pickers, and prompts may follow the OS language; GRID-owned text remains English.

Tone examples (not universal canned strings):

- `Unable to move the selected files.`
- `Permission denied. Choose another location or review folder access.`
- `Some files were not copied. Review the results before retrying.`
- `This folder is empty.`
- `The file changed after it was indexed. Refresh the item before continuing.`

Always reflect the actual operation/error state.

## 9. Accessibility and Usability

Follow the Design System and native accessibility guidance:

- normal text contrast at least 4.5:1; large text at least 3:1;
- meaningful control boundaries/graphics at least 3:1 where applicable;
- never use color as the only status or selection signal;
- provide accessible names, roles, states, and announcements;
- support keyboard navigation and visible focus on desktop;
- preserve focus on dialog open/close and after operations;
- respect text scaling, reduced motion, and high-contrast modes;
- use touch-friendly targets (Design System target: 48 dp on Android);
- do not hide essential information/actions only on hover;
- ensure errors and progress are understandable to assistive technology.

Do not claim WCAG compliance based only on code inspection. Record actual checks and limitations.

## 10. Visual QA and Evidence

A screen is not complete merely because it compiles.

When tooling and target environment permit:
1. Build and run the target screen.
2. Inspect an actual screenshot at realistic window/device dimensions.
3. Check light and dark themes.
4. Check narrow and wide layouts where supported.
5. Inspect typography, alignment, row density, clipping, contrast, focus/selection, and hierarchy.
6. Exercise real interactions.
7. Run available UI/accessibility tests.

Use Design System Section 17. Validate each platform independently; one platform's screenshot does not prove native quality on the others. Never claim visual QA passed unless rendered UI was inspected. State when visual validation remains outstanding.

## 11. Efficient Workflow

For a non-trivial screen: identify platform, user task, SRS IDs, and MVP priority; inspect existing components and relevant Design System sections; identify reusable/native controls; state hierarchy and key states briefly; implement a small coherent slice; verify behavior and rendering; report requirements, components, tokens, states, accessibility checks, tests, and limitations.

Do not redesign unrelated screens, introduce a component system for a one-off element, or run duplicate visual agents without a clear independent review purpose.

## 12. Definition of Done

A UI task is complete only when it follows GRID and native conventions; supports the actual workflow; handles relevant interaction/failure states; uses accurate English-only GRID copy; preserves user data; checks accessibility/adaptive behavior; records rendered visual evidence or its absence; reports actual test results; and introduces no unrelated decorative redesign.
