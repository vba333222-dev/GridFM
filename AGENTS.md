# AGENTS.md — GRID File Manager

This document contains the primary instructions for coding agents and automated contributors to the GRID File Manager repository. These instructions apply to the entire repository unless a folder contains a more specific `AGENTS.md`. More specific instructions may narrow scope, but must not violate the security and architecture principles stated here.

> **Status:** Initial baseline. Adjust paths and commands once repository structure and toolchain are finalized. Do not assume example commands that have not been confirmed as official project commands.

---

## 1. Product Mission

GRID File Manager is the **Ultimate File Management System** for Windows, Linux, Android, and macOS.

Core product principles:
- local-first and offline-first for core functionality;
- privacy-first; no file uploads without explicit user consent;
- native UI for each operating system;
- shared domain logic through Rust Shared Core where appropriate;
- original files remain in their original location unless the user explicitly requests a file operation;
- features available only when supported by the OS, provider, and permissions;
- **no AI features in MVP**.

## 2. Instruction Priority Order

When instructions conflict, follow this order:

1. Safety, security, privacy, and data-integrity requirements.
2. Explicit Product Owner approval and current decision documents / ADRs.
3. `docs/product/MVP-Scope.md` and current SRS.
4. Technical Architecture and Security Architecture.
5. Platform Support Matrix and Design System.
6. Current task instructions.
7. Agent implementation preferences.

Do not infer architectural changes from ambiguous task requests. If a change affects cross-platform contracts, data models, security, or public APIs, propose an ADR or mark it as a required decision before implementation.

## 3. Required Documents to Read

Before working on tasks that impact domain logic, database, file operations, security, UI, or platform integration, read relevant sections from:

- `docs/product/MVP-Scope.md`
- `docs/product/SRS.md`
- `docs/architecture/Architecture.md` or the architecture filename used by the repository
- `docs/architecture/Security-Architecture.md`
- `docs/architecture/database-design.md`
- `docs/architecture/API-Specification.md` and `docs/architecture/OpenAPI.yaml` when touching cloud APIs
- `docs/development/Testing-Strategy.md`
- `docs/design/design-system.md`
- `docs/development/Platform-Support-Matrix.md`
- Related ADRs in `docs/adr/`

If a file is not yet in the repository, do not invent its contents. Report missing documents and proceed cautiously with existing instructions.

## 4. Architecture Boundaries

### 4.1 Native UI, shared domain

The designated architecture stack:
- Windows: C# / WinUI 3, Windows SDK and Win32 APIs.
- Linux: Rust / GTK4 / Libadwaita, GIO/GLib/D-Bus.
- Android: Kotlin / Jetpack Compose, SAF, WorkManager, Keystore.
- macOS: Swift / SwiftUI + AppKit, FileManager, security-scoped bookmarks, Keychain.
- Shared domain/core: Rust.

Do not replace all UI with a single cross-platform framework without an ADR and Product Owner approval.

### 4.2 Rust Shared Core Responsibilities

Rust Shared Core contains domain logic that is genuinely reusable across platforms, such as:
- domain types and provider-aware file references;
- generic file operations that do not violate provider semantics;
- hashing and duplicate grouping;
- local index primitives and reconciliation logic;
- tag and workspace domain operations;
- operation journal;
- shared policies and validation.

Rust Core **must not** assume:
- unrestricted filesystem access;
- paths are permanent identities;
- all providers support rename/move/trash the same way;
- all operating systems have watchers with identical semantics;
- UI threads are safe for blocking operations;
- all file operations are atomic.

Platform adapters are responsible for OS APIs, permissions, bookmark/URI grants, recycle bin/trash, native file pickers, lifecycle, and provider-specific behavior.

### 4.3 FFI/JNI

For C#/Swift use a narrow, versioned C ABI boundary. For Android use JNI through a controlled interface.

Required:
- opaque handles;
- ownership/lifetime documented;
- buffers length-delimited;
- stable error codes;
- ABI version check;
- cancellation/progress contract;
- thread-safety contract;
- input validation at boundary.

Prohibited:
- exposing Rust internal structs directly;
- passing references/pointers with unclear lifetime;
- storing callback pointers without lifetime/disposal mechanisms;
- making cross-language calls per-row or per-byte when a batch API is available;
- assuming Rust panics may cross FFI boundaries.

## 5. File Operation Safety Rules

These rules are non-negotiable.

1. Never execute a destructive operation before revalidating permissions and target identity.
2. Never silently overwrite.
3. Provide preview/dry-run for batch operations or wide-impact destructive operations.
4. Distinguish trash/quarantine from permanent deletion.
5. Do not claim undo is available if the underlying operation cannot be recovered.
6. Multi-file operations must report completed, failed, skipped, pending, and partial results.
7. Do not assume rename/move/copy is atomic across volumes or providers.
8. Use bounded memory and streaming for hashing or copying large files.
9. Handle symlinks, junctions, reparse points, hard links, Unicode, path normalization, case sensitivity, permission changes, file locks, removable media, and network/disconnected providers.
10. Prevent path traversal during archive extraction. Reject or quarantine absolute paths, `..` traversal, symlink escapes, and dangerous target names.
11. Avoid TOCTOU: revalidate immediately before action, use handle-based APIs when available, and do not rely on stale path checks alone.
12. Do not delete source files when creating previews, conversion outputs, sanitized copies, or workspaces.

All file operations must have tests for success, permission denied, conflict, cancellation, partial failure, file changed, provider unavailable, and restart/recovery as applicable.

## 6. Privacy and Security

- No upload of files or sensitive metadata without explicit user configuration and consent.
- Do not add telemetry that sends filenames, paths, file content, clipboard, or private metadata by default.
- Do not print tokens, passwords, encryption keys, file contents, or personal paths to logs.
- Credentials and key material must not be stored in plaintext in SQLite or config files.
- Use the OS credential/key store when available.
- Do not implement cryptography yourself. Use maintained libraries with reviewed designs.
- Do not claim E2EE if the design is only encryption at rest.
- Parsers and previews for untrusted formats must be treated as an attack surface.
- Do not execute macros, scripts, shells, executables, or embedded active content during preview.
- Automation and extensions (if added later) must use allowlisted actions and permission scopes; do not add arbitrary shell execution.
- Do not disable TLS certificate validation, code signing, sandboxes, or OS security controls to “fix” tests.
- Vulnerability, dependency, and license findings must be reported, not silently ignored.

## 7. Database and File Identity

- SQLite is the baseline for local metadata storage.
- Use versioned, deterministic migrations that can be tested from empty and from previous versions.
- Enable foreign key enforcement and transactions as needed.
- Do not store file contents in the database for routine metadata features.
- Indexes are rebuildable caches; the filesystem/provider is the source of truth.
- File references must be provider-aware and able to store provider IDs, object IDs, URIs, and scope metadata.
- Do not use paths as permanent identity.
- Do not infer exact duplicates based on filename, extension, or file size alone.
- Hash results must record the algorithm, size, completion status, and any errors or cancellation.

Every schema change must include a migration, a downgrade/rollback strategy (if supported), tested migrations, and an assessment of impact on existing data.

## 8. UI and Design System

- Follow `docs/design/design-system.md`; do not create new color or typography systems per feature.
- Brand palette: Storm Grey `#5A6068`, Matte Black `#1C1D20`, Safety Orange `#FF5F00`, with established pastel support palette.
- Do not use color as the only status indicator.
- Prioritize readable density and utility layout; a file manager is a work tool, not a marketing landing page.
- Do not make all controls large cards or use excessive glassmorphism, glow, gradient meshes, neon, or distracting decoration.
- Use native or approved icon systems; do not use emoji as control icons.
- Ensure keyboard access, focus order, contrast, text scaling, reduced motion support, and screen reader compatibility.
- Do not force desktop patterns onto Android.
- Provide loading, empty, error, permission-denied, offline, unsupported, and partial-success states.

## 9. Implementation Rules

### 9.1 Before Coding

For each task:
1. Read requirements and relevant documentation.
2. Identify affected modules and platforms.
3. Check whether changes require an ADR, migration, API contract, permission change, or design update.
4. Plan implementation steps that are appropriately sized.
5. Identify tests that will prove the behavior.
6. State assumptions and unproven risks.

Do not start large refactors for small tasks without clear justification.

### 9.2 While Coding

- Make changes as small as possible while remaining complete.
- Follow the repository's established formatter, linter, naming, and error-handling conventions.
- Avoid `unwrap()`/panic on untrusted input or I/O paths; use explicit error handling.
- Avoid Rust `unsafe` except when truly necessary; document invariants and add tests.
- Do not swallow errors with `catch-all`, `unwrap_or_default`, or log-only behavior if it masks failure.
- Do not introduce dependencies for small functions without evaluating maintenance, security, licensing, binary size, and platform compatibility.
- Do not manually edit generated files unless the generator workflow requires it.
- Do not add features outside MVP scope without approval.
- Do not create endpoints, APIs, or database schemas the task does not require.

### 9.3 After Coding

- Run formatter and lint on changed sections.
- Run relevant unit, integration, and platform tests.
- Run a minimal build on affected targets.
- Report the commands actually run and their results.
- If tests cannot run, explain why; do not claim success.
- Update docs, ADRs, and CHANGELOG if contracts or behavior change.
- Review the diff for accidental changes, debug code, secrets, generated artifacts, and dependency drift.

## 10. Testing Requirements

Tests must be layered:
- unit tests for domain logic;
- component tests for adapters;
- integration tests for filesystem/database/FFI;
- platform tests for permissions and OS behavior;
- regression tests for fixed bugs;
- security tests for file paths, archives, parsers, and permissions;
- performance tests for large folders, large files, indexing, hashing, and memory.

Use temporary directories and fixture files; do not use personal user data. Test destructive operations only on dedicated fixtures or sandboxes.

Do not write tests that pass only because errors are ignored. Assert results, partial state, and error semantics.

## 11. Repository Hygiene

Target monorepo structure (can be simplified early in the project):

```text
apps/
  windows/
  linux/
  android/
  macos/
crates/
  grid-domain/
  grid-fs/
  grid-index/
  grid-hash/
  grid-duplicates/
  grid-journal/
  grid-preview/
  grid-archive/
  grid-ffi/
services/              # only when cloud development is approved
contracts/
docs/
  adr/
tests/
  fixtures/
  integration/
  security/
tooling/
```

Do not create empty folders or crates just to make the structure appear complete. Add modules when there is genuine need and clear ownership.

Do not commit:
- secrets, private keys, tokens, credentials;
- user file samples or personal data;
- local databases, caches, or indexes from developer machines;
- large build artifacts that should be generated by the pipeline;
- scan results containing sensitive data.

## 12. Dependencies, Licensing, and Supply Chain

Before adding a dependency:
- check licensing and compatibility with commercial distribution;
- check maintenance/activity and security advisories;
- evaluate whether native libraries or toolchains are truly needed;
- document the reason for use and alternatives considered;
- pin or lock versions through standard ecosystem mechanisms;
- avoid duplicate dependencies that perform the same work.

Do not ignore scanner findings without documented risk acceptance and approval.

## 13. Cloud Boundaries

GRID Private Cloud is not part of the local-only MVP. Do not add cloud calls to local file manager paths merely to simplify implementation.

When cloud development is approved:
- all objects, metadata, caches, queues, audits, indexes, backups, restores, and shares must be tenant-scoped;
- server-side authorization is the source of truth;
- client-supplied tenant IDs are not proof of access;
- do not include tenant IDs from requests in queries without membership authorization;
- do not expose raw bucket credentials to clients;
- tenant isolation tests are required for read, list, write, download, share, restore, and delete operations.

## 14. AI Restriction

**AI is not part of MVP and must not be added by agents spontaneously.**

Prohibited in MVP:
- calling LLM or AI APIs;
- adding embeddings or vector databases for semantic search;
- adding local model inference;
- labeling features as AI-powered;
- sending files to third-party AI services.

Deterministic processing such as SHA-256, metadata parsing, filename templates, regex, and conventional parsing are permitted within scope and appropriate security review.

## 15. Coding Agent Report Format

At the end of a task, report using this format:

```text
Summary
- What changed and why.

Files changed
- List of main files and purpose of changes.

Requirements
- Requirements and acceptance criteria met.

Validation
- Commands actually run.
- Test/build/lint results.
- Platforms actually tested.

Security and data integrity
- Risks examined.
- Whether there were destructive operations, permission changes, schema changes, or data migrations.

Known limitations
- What is not yet supported or tested.

Follow-up
- Work that is genuinely needed next.
```

Do not claim “production-ready”, “fully secure”, “all tests pass”, or “cross-platform supported” without matching evidence.

## 16. Definition of Done

A task can be closed when:
- behavior matches requirements and acceptance criteria;
- changes follow boundaries and platform conventions;
- errors, permissions, cancellation, and partial failures are handled;
- relevant tests pass and evidence is recorded;
- no secrets or sensitive data appear in diffs or logs;
- documentation, migrations, and ADRs are updated as needed;
- limitations are stated explicitly.

Final principle: **better to report limitations honestly than make risky assumptions about user files.**

# 17. Language and Localization Policy

**English is the sole official project language for GRID File Manager.**

All project artifacts, technical implementation, development instructions, and application-owned user interfaces must use English.

## 17.1 Documentation Language

All documentation must be written in English, including:

- Product Blueprint and SRS.
- Architecture and Architecture Decision Records.
- Database Design and API Specification.
- Security Architecture.
- Design System.
- Development Roadmap and Testing Strategy.
- Developer guides and AI agent instructions.

When creating or updating documentation:
- Use clear, professional technical English.
- Preserve the original technical meaning and requirements.
- Do not silently change architectural decisions during translation.
- Maintain existing requirement IDs, API names, schema identifiers, and ADR references.
- Avoid unnecessary repetition and verbose explanations.

Existing Indonesian documentation must be progressively normalized into English without changing its technical meaning.

## 17.2 Code and Development Language

All source code and development artifacts must use English.

This includes:
- Variable, function, class, module, and type names.
- Code comments and docstrings.
- Test names, descriptions, and fixtures.
- Commit messages and branch names.
- Error messages intended for developers.
- Diagnostic logs and internal documentation.

Do not introduce Indonesian identifiers or comments into the codebase.

## 17.3 Application Language

**GRID MVP must ship with an English-only user interface.**

All application-owned text must be in English, including:
- Navigation, menus, and toolbars.
- Buttons and action labels.
- Dialogs and confirmation messages.
- Empty, loading, error, and permission states.
- Notifications and operation progress.
- Settings and preferences.
- Onboarding, help, accessibility labels, and tooltips.

Do not introduce Indonesian UI strings or mixed-language interfaces.

Use consistent, natural, professional English suitable for an international software product.

## 17.4 Localization Architecture

English is the canonical source language for all application strings.

- Keep application-owned UI strings separate from domain logic.
- Use the appropriate native resource mechanism for each platform.
- Avoid scattering hardcoded user-facing strings throughout the codebase.
- Use stable resource keys for application-owned text.
- Keep date, time, number, and file-size formatting locale-aware.
- Default the application locale to English.
- Do not implement additional translations or a language-switching feature in MVP unless explicitly approved.

The architecture should allow future localization without requiring changes to core business logic.

## 17.5 Native Operating System Interfaces

Native operating system dialogs, permission prompts, file pickers, and system-owned interfaces may follow the user's OS language.

GRID must not compromise native platform integration merely to force system-owned interfaces into English.

All text controlled by GRID must remain English.

## 17.6 AI Agent Requirements

AI agents must:
1. Write all project artifacts and code in English.
2. Never introduce Indonesian UI strings.
3. Preserve technical meaning when translating existing documentation.
4. Maintain consistent terminology across documents, APIs, and source code.
5. Report existing language inconsistencies when discovered.
6. Never translate user-provided filenames, file contents, or other user data automatically.

This policy applies to all platforms and all project contributors.
