---
name: grid-security-filesystem
description: Use when implementing or reviewing GRID filesystem access, file operations, provider adapters, indexing permissions, archive extraction, preview/parser boundaries, FFI safety, cryptography boundaries, or security-sensitive file handling.
---

# GRID Security and Filesystem Engineering

This skill governs security-sensitive interactions with user files and provider resources. Treat filenames, paths, URIs, metadata, archive entries, imported databases, and file content as untrusted input.

## 1. Required Project Context

Read relevant sections only:

- `AGENTS.md` — file-operation, privacy, security, and AI restrictions.
- `docs/architecture/Security-Architecture.md` — trust boundaries and controls.
- `docs/architecture/Architecture.md` — native adapters, Rust Core, process boundaries, lifecycle.
- `docs/architecture/database-design.md` — provider references, access scopes, and sensitive fields.
- `docs/product/SRS.md` and `docs/product/MVP-Scope.md` — requirements and release constraints.
- `docs/development/Platform-Support-Matrix.md` and `docs/development/Testing-Strategy.md` — platform behavior and security tests.
- `docs/adr/ADR-0003-ffi-integration.md` — ABI and ownership.
- `docs/adr/ADR-0005-file-provider-abstraction.md` — references, grants, capabilities, operations.
- `docs/adr/ADR-0006-indexing-strategy.md` — watcher/reconciliation behavior.
- `docs/adr/ADR-0007-preview-engine.md` — read-only preview and parser isolation.
- `docs/adr/ADR-0008-crypto-strategy.md` — cryptographic boundaries and MVP exclusions.

Check ADR status. `Proposed` means the design still requires PoC and approval.

## 2. Security Principles

- Least privilege and default deny.
- Use OS/provider-granted access; never bypass sandbox, permissions, code signing, TLS verification, or OS security controls.
- Require explicit user scope/consent for indexing, sync, sharing, and destructive operations.
- Treat file/provider state as mutable; revalidate immediately before operations.
- Fail safely and preserve recoverable data when access, integrity, or provider state is uncertain.
- Report partial outcomes truthfully.
- Keep secrets and sensitive metadata out of logs, exports, source control, and ordinary settings.
- No AI processing, cloud inference, or upload of local file content in MVP.
- Never claim universal secure deletion, universal recovery, anti-forensics, or “unhackable” security.

## 3. Provider-Aware Identity and Access

Do not model every file as a Rust `PathBuf` or URI string.

A provider-aware reference may require a GRID-local reference ID, provider instance/account/root scope, opaque provider object ID, provider-specific locator, parent reference, observed name/metadata, access state, reference state, and last validation time.

Rules:

- A path/URI/locator is a lookup mechanism, not proof of object existence or permission.
- A provider object ID is opaque and meaningful only within its provider scope.
- Names and cached metadata can become stale; they are not permanent identity.
- A file reference and an OS/provider access grant are separate concepts.
- Grants may be revoked, expire, or be lifecycle-scoped.
- Do not log/export security-scoped bookmarks, persisted URI grants, tokens, or opaque access state casually.
- Never fabricate filesystem paths for Android SAF documents.
- Respect macOS security-scoped bookmark start/stop lifecycle.
- Respect Windows picker/handle/ACL and Linux GIO/portal semantics.
- Do not assume platform APIs or capabilities are identical.

### Runtime capabilities

Discover capabilities for the relevant provider and object/folder scope. Distinguish supported, unsupported, unknown, and temporarily unavailable due to permission/provider state. A capability report is not a guarantee that the next operation cannot fail. Revalidate immediately before mutation. Handle permission revocation, offline provider, removed volume, stale reference, missing object, read-only access, and limited lifecycle. Do not expose unsupported actions as guaranteed UI actions.

## 4. Safe File Operation Contract

For copy, move, rename, create, replace, trash, permanent delete, restore, and batch operations:

1. Validate the user's authorized scope.
2. Resolve and revalidate source identity/access.
3. Resolve and revalidate destination access and capabilities.
4. Detect name conflicts and apply only an explicit conflict policy.
5. Preview broad/destructive/batch operations where required.
6. Stream data with bounded buffers; do not load large files wholly into memory.
7. Track progress and cancellation honestly.
8. Track per-item outcomes: pending, succeeded, failed, skipped, partial, cancelled.
9. Verify output where required.
10. Record results without unnecessarily exposing sensitive paths.
11. Reconcile provider state after completion or partial failure.

Never silently overwrite; assume cross-volume/provider move is non-atomic unless proven otherwise; claim undo only if recovery is technically available; permanently/bulk delete only with explicit intent and clear scope; treat hidden UI controls as no substitute for authorization; delete no original file because of workspace, preview, conversion, or cache management; do not interpret permission denial as deletion.

### Path and race defenses

Defend against traversal and normalization ambiguity. Consider symlinks, junctions, reparse points, hard links, case sensitivity, Unicode normalization, reserved names, and provider aliases. Avoid TOCTOU assumptions; prefer handle-based APIs where available and revalidate immediately before action. Do not follow links outside authorized scope unless explicitly allowed and safely constrained. Handle locks, concurrent modification, volume removal, low storage, and provider disconnects.

## 5. Archive Extraction

Treat archives as hostile input.

Before extraction, inspect entry names/types/counts/declared sizes/nesting; reject absolute paths, `..`, drive/UNC escapes, destination escapes, and unsafe link entries; enforce per-handler limits for entries, expanded size, compression ratio, nesting, memory, CPU/time, and temporary storage; normalize destination paths and ensure they remain beneath the selected target; decide conflict/overwrite policy before writing.

During extraction, stream with bounded memory, report per-entry outcomes, handle cancellation/partial extraction truthfully, execute no scripts/macros/binaries/active content, and preserve the source archive unless the user explicitly requests otherwise.

Test traversal entries, absolute paths, link escapes, duplicate names, Unicode edge cases, oversized metadata, decompression bombs, corrupt archives, cancellation, and disk-write failures.

## 6. Indexing and Watcher Security

- Index only user-selected/permitted scopes.
- Do not read file contents for ordinary metadata indexing.
- Watchers are hints/invalidation signals, not durable complete history.
- Expect dropped, duplicated, coalesced, delayed, and out-of-order events.
- Reconcile using provider enumeration after event loss, restart, permission changes, disconnected volumes, or stale cursors.
- Never report an interrupted scan as complete.
- Permission revocation is not deletion.
- Keep rebuildable observations separate from durable tags/workspaces/user data.
- Index rebuild must not modify source files or silently remove durable organization.
- Hash only when approved by feature/policy; use streaming SHA-256 and verify freshness.
- Duplicate detection creates candidates only; it never auto-deletes.

## 7. Preview and Parser Boundaries

Preview is read-only and is an attack surface.

- Execute no scripts, macros, formulas, embedded executables, or active content.
- Fetch no external links or embedded remote resources by default.
- Apply format-specific input/output, memory, CPU/time, recursion, page/entry/frame, and temporary-storage limits.
- Run complex parsers outside the main UI process where practical. A worker thread alone is not a security boundary.
- Use OS sandboxing/helper-process isolation where practical.
- Parser workers must not have unnecessary network or broad filesystem access.
- Validate worker output type/size in the parent process; worker crash must not crash the main app.
- Defer a format if available isolation/limits are insufficient.
- Put temporary preview artifacts in private app storage; bound lifetime/size and clean on success, failure, cancellation, and startup cleanup.
- Cache keys must account for provider identity and freshness, not filename/path alone.
- Treat preview cache as potentially sensitive derived data.

Do not claim format support merely because a library lists the format. Require a format-specific PoC, security, licensing, packaging, and test review.

## 8. FFI and Memory-Safety Boundary

Follow ADR-0003 and `AGENTS.md`:

- Use a narrow, versioned C ABI for Windows/macOS host integration and the approved JNI boundary for Android.
- Use opaque handles and explicit ownership/lifetime.
- Use length-delimited buffers and stable error codes.
- Validate pointers, lengths, enum values, encodings, and handle state at the boundary.
- Define ABI version, thread-safety, cancellation, progress, shutdown, and buffer ownership.
- Do not expose Rust internal structs/references or Rust's unstable native ABI to foreign runtimes.
- Do not let Rust panics or foreign exceptions cross unsupported ABI boundaries; contain/map failures to documented errors.
- Avoid callbacks until re-entrancy, thread, lifetime, and disposal behavior are designed and tested.
- Prefer batch APIs over per-byte/per-row foreign calls.
- A successful compile does not prove FFI safety.

Test invalid handles, disposal, cancellation, buffer ownership, concurrency, shutdown races, error mapping, ABI version mismatch, and panic containment as applicable.

## 9. Cryptography and Secrets

MVP exclusions are binding unless explicitly changed:

- No GRID Vault implementation in MVP.
- No E2EE protocol or client-side encrypted cloud storage in MVP.
- No custom cryptographic algorithms or protocols.
- SHA-256 is a hash for integrity comparison/duplicate candidates; it is not encryption and does not authenticate a file against an attacker.
- Do not add SQLCipher or a proprietary encrypted database incidentally.
- ADR-0008 candidates are not production-approved without security review and approval.
- Never store passwords, access tokens, raw keys, or key-encryption keys in ordinary SQLite fields, logs, source control, or plaintext configuration.
- For an approved future feature, use appropriate OS secure storage/key management with documented lifecycle/fallback behavior.
- Managed cloud encryption at rest is not E2EE.

Do not claim SQLite is encrypted merely because the device uses full-disk encryption.

## 10. Security Testing and Review

Produce evidence, not reassuring prose. Use isolated temporary directories, test databases, fake providers, and deterministic fixtures. Never test destructive behavior against personal files or production data.

Test applicable cases:

- provider: denied/revoked permission, offline provider, media disconnect, stale/moved/missing reference, read-only capability, symlink/junction/reparse escape, path normalization, concurrent modification, file locks, cross-provider partial failure, overwrite conflict, cancellation, process termination;
- index: scope enforcement, watcher loss, reconciliation, interrupted scans, index rebuild preserving durable data, stale fingerprint invalidation, same-size/different-content files, no auto-delete;
- archive/parser: traversal/link escape, resource exhaustion, malformed content, timeout/memory limit, worker crash containment, no active content/network fetch, source unchanged;
- FFI: invalid input, ownership/lifetime, cancellation/shutdown, concurrency/thread affinity, panic containment, error mapping, ABI compatibility.

Fuzz untrusted parser/input boundaries where tooling and target justify it. Unit tests do not replace real platform tests or independent security review.

## 11. Workflow

For security-sensitive work: identify assets, trust boundaries, attacker-controlled inputs, permissions, and failure modes; read relevant requirements/ADRs; describe threat/abuse cases; make the smallest complete change; add negative/fault-injection tests; run focused/platform checks; inspect logs/exports/diffs for sensitive-data exposure; report verified controls, untested platforms, and residual risks.

Ask for approval when a change destructively affects user data, changes a public security/FFI contract, alters the threat model, or resolves an unresolved architecture decision. Do not pause for routine implementation details.

Never claim a feature is secure, hardened, or penetration-tested without evidence and a clearly stated test scope.
