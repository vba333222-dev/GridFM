# GRID File Manager — Security Architecture

**Document:** `Security-Architecture.md`  
**Product:** GRID File Manager  
**Version:** 1.0  
**Status:** Proposed security baseline  
**Prepared:** 14 November 2026  
**Related documents:** `blueprint.md`, `architecture.md`, `SRS.md`, `database-design.md`, `API-Specification.md`, `OpenAPI.yaml`

---

## 1. Purpose

Dokumen ini mendefinisikan arsitektur keamanan GRID File Manager untuk seluruh komponen produk:

- aplikasi native Windows, Linux, Android, dan macOS;
- Rust Shared Core dan platform adapters;
- local database, index, cache, dan encrypted local vault;
- parser, previewer, archive handler, dan batch processor;
- automation engine dan plugin/extension ecosystem;
- GRID Private Cloud, Cloud REST API, object storage, sync engine, dan GRID Instant Share;
- proses build, update, deployment, logging, backup, dan operational support.

Tujuan utamanya adalah memastikan bahwa GRID File Manager:
1. melindungi file lokal dan metadata pengguna;
2. tidak memperoleh akses filesystem melebihi izin yang diberikan;
3. memperlakukan semua file eksternal sebagai input yang tidak tepercaya;
4. tidak mengunggah file tanpa tindakan atau konfigurasi eksplisit pengguna;
5. mencegah akses lintas tenant pada GRID Private Cloud;
6. melindungi kredensial, token, encryption keys, dan transfer capability;
7. memiliki proses pengujian keamanan dan release gate yang dapat diverifikasi.

Dokumen ini adalah baseline arsitektur, bukan sertifikasi keamanan atau bukti bahwa implementasi sudah aman. Setiap kontrol harus diterjemahkan menjadi desain rinci, konfigurasi, kode, dan test evidence.

## 2. Security objectives

| ID | Objective | Security outcome |
|---|---|---|
| SO-001 | Confidentiality | File, metadata, credentials, and keys are accessible only to authorized principals |
| SO-002 | Integrity | File operations, sync changes, metadata, and updates cannot be silently tampered with |
| SO-003 | Availability | Resource exhaustion, malicious files, and service failures are controlled and recoverable |
| SO-004 | Least privilege | Apps, services, workers, and extensions use only the permissions they need |
| SO-005 | Tenant isolation | One tenant cannot read, modify, enumerate, or infer another tenant's protected data |
| SO-006 | User control | User decides which local content is indexed, synchronized, or shared |
| SO-007 | Recoverability | Interrupted operations and service failures have defined recovery behavior |
| SO-008 | Accountability | Security-sensitive actions and privileged access are auditable |
| SO-009 | Supply-chain integrity | Dependencies, installers, updates, and extension packages are verified |
| SO-010 | Transparency | Product claims accurately describe encryption, recovery, privacy, and platform limitations |

## 3. Security principles

1. **Local-first security:** local file management remains available without cloud authentication.
2. **Native permission model:** use OS-granted access mechanisms; do not bypass platform security controls.
3. **Default deny:** access is denied unless a valid permission and authorization path exists.
4. **Least privilege:** separate UI, core, parser helpers, cloud services, workers, and administrative roles.
5. **Explicit consent:** sync/share is opt-in and scoped; indexing scope is visible and controllable.
6. **Server-side authorization:** UI state and opaque IDs never substitute for access checks.
7. **Defense in depth:** combine OS controls, application validation, database constraints, RLS, storage isolation, and monitoring.
8. **Secure by design:** define threat models and abuse cases before implementing high-risk features.
9. **Fail safely:** on uncertainty, corrupted state, revoked access, or integrity failure, stop the operation and preserve recoverable data.
10. **Minimize secrets:** store and expose credentials only where needed and for the shortest practical time.
11. **No silent destructive behavior:** deletion, overwrite, expiration, automation, and restore actions are previewed and recorded.
12. **No AI in the initial release:** no model endpoint, semantic embedding store, or external AI processing is required.

## 4. Scope, assumptions and exclusions

### 4.1 In scope

- local filesystem and provider access;
- local indexing, metadata, tags, workspaces, and operation journal;
- local vault and sensitive metadata handling;
- preview and archive parsing;
- automation and extension security;
- OAuth-based cloud authentication and device management;
- tenant authorization and isolation;
- object storage upload/download grants;
- synchronization and conflict resolution;
- public share capability security;
- logs, telemetry, updates, backups, incident response, and security testing.

### 4.2 Assumptions

- Native applications are distributed as signed builds for supported platforms.
- Cloud API is reachable only through authenticated TLS connections, except deliberately public share redemption endpoints.
- Cloud relational data and object bytes are separate storage domains.
- Physical cloud infrastructure may be shared across tenants, but tenant-level authorization and data separation are mandatory.
- User files may contain malware, malformed structures, private information, or intentionally hostile parser inputs.
- Users may operate GRID on untrusted networks and devices.
- External providers (SMB, SFTP, WebDAV, NAS, and third-party clouds) have different security and capability models.

### 4.3 Not claimed

GRID File Manager must not claim:
- that an encrypted vault is invisible or anti-forensic;
- that files can always be securely erased from SSDs, copy-on-write filesystems, cloud replicas, or backups;
- that all permanently deleted files can be recovered;
- that metadata sanitization removes every possible metadata channel;
- that all file formats are safely previewable or fully compatible;
- that local network transfer is automatically safe because both devices are on the same LAN;
- that managed server-side encryption is equivalent to end-to-end encryption;
- that hiding a UI element is authorization;
- that a product is “unhackable” or “military-grade.”

## 5. System security context and trust boundaries

### 5.1 Security context

```text
+---------------------------- USER DEVICE -----------------------------+
|                                                                      |
|  OS Security Boundary                                                |
|  +---------------------------------------------------------------+   |
|  | GRID Native UI                                                 |   |
|  |   |                                                             |   |
|  |   +--> Platform Adapter --> OS file/permission APIs             |   |
|  |   |                                                             |   |
|  |   +--> Rust Shared Core --> Local SQLite / Index / Journal      |   |
|  |                     |                                           |   |
|  |                     +--> Isolated Preview/Parser Helpers        |   |
|  |                     +--> Automation Engine                      |   |
|  |                     +--> Optional Encrypted Vault               |   |
|  +---------------------------------------------------------------+   |
|       |                        |                                     |
|       | OS Credential Store    | Explicitly selected local files    |
|       v                        v                                     |
|  Keychain / Keystore /    Local filesystem / SAF / providers         |
|  Secret Service / DPAPI                                                |
+-----------------------------+----------------------------------------+
                              |
                       Untrusted Network
                              |
+-----------------------------v GRID PRIVATE CLOUD -------------------+
| API Gateway / Rate Limiter                                            |
|      |                                                               |
| Identity & Session Service                                            |
|      |                                                               |
| Tenant Authorization / Policy Enforcement                           |
|      |                   |                     |                      |
| Metadata DB + RLS   Object Storage       Queue / Workers              |
|      |                   |                     |                      |
| Audit / Logs / Metrics / KMS / Backups / Restore                      |
+----------------------------------------------------------------------+
```

### 5.2 Trust boundaries

| Boundary | Data crossing it | Required controls |
|---|---|---|
| User ↔ local application | Files, commands, credentials | Explicit permissions, input validation, safe confirmations |
| UI ↔ Shared Core | Requests, references, result buffers | Versioned FFI, ownership rules, typed errors, no arbitrary pointer access |
| App ↔ OS credential store | Tokens, key references, protected material | OS-protected APIs, access controls, no plaintext fallback without warning |
| App ↔ local providers | Paths, URIs, file content | Provider capability checks, permission revalidation, path/symlink safety |
| App ↔ parser/preview helper | Untrusted file bytes and metadata | Process isolation, resource limits, restricted filesystem/network access |
| Device ↔ cloud API | Tokens, metadata, sync requests | TLS, OAuth PKCE, server authorization, rate limiting |
| API ↔ metadata DB | Tenant records and authorization context | Scoped DB role, parameterized queries, RLS/composite constraints |
| API ↔ object storage | Object keys and transfer grants | Private buckets, scoped short-lived grants, checksum validation |
| Queue ↔ worker | Tenant-scoped asynchronous jobs | Signed/trusted job producer, tenant context validation, idempotency |
| Cloud service ↔ administrator | Privileged operational access | Least privilege, just-in-time access, approval, audit |
| GRID ↔ external connector | Provider credentials and remote content | Credential isolation, TLS/host verification, provider-specific scopes |

### 5.3 Security zones

- **Client zone:** considered potentially compromised; server must never trust client-side authorization decisions.
- **Control plane:** identity, tenant, quota, policy, and API services.
- **Data plane:** object storage and transfer endpoints.
- **Worker plane:** background jobs such as hashing, cleanup, metadata processing, and restore.
- **Management plane:** deployment, KMS, monitoring, backup, and administrator access.

Do not combine management-plane credentials with ordinary application service credentials.

## 6. Assets and data classification

### 6.1 Assets

| Asset | Examples | Impact if compromised |
|---|---|---|
| User file contents | Documents, photos, archives, source code | High confidentiality and integrity impact |
| File metadata | Names, paths, sizes, timestamps, tags, workspace names | Privacy and inference risk |
| Local index | File inventory and extracted text where enabled | Reveals user activity and data structure |
| Vault content and keys | Encrypted files, vault key material, recovery material | Potential total loss or exposure |
| Account sessions | Access/refresh tokens | Account and cloud compromise |
| Device identity | Device registration, key material, revocation state | Unauthorized device access |
| Tenant data | File/folder metadata, versions, sync state | Cross-customer data leakage |
| Share capabilities | Secret share token, redemption handle | Unauthorized file download |
| Cloud object keys | Internal object references | Object exposure if authorization bypass occurs |
| Encryption keys | KMS key references, data-encryption keys | Data confidentiality failure |
| Automation rules | Triggers, conditions, actions, scope | Unauthorized file movement/deletion/upload |
| Plugin packages | Previewers, processors, connectors | Code execution or data exfiltration |
| Update artifacts | Installer, update manifest, signatures | Supply-chain compromise |
| Audit and support logs | Access, denied attempts, admin activity | Accountability failure or privacy leak |

### 6.2 Classification

| Level | Data type | Minimum handling |
|---|---|---|
| Public | Public product documentation and release notes | Integrity and origin protection |
| Internal | Non-sensitive app configuration and operational details | Access control |
| Confidential | Filenames, paths, tags, workspace metadata, device IDs, usage information | Restricted access, minimized logging, protected transport |
| Highly confidential | File contents, credentials, private keys, vault keys, tokens, customer content | Strong access control, encryption, strict retention, no routine logging |

Treat filenames, folder hierarchy, timestamps, hashes, and tags as confidential metadata. They can reveal sensitive information even when the file bytes are not disclosed.

## 7. Threat model

### 7.1 Threat actors

- casual local user with access to the device;
- malicious local process or malware;
- attacker delivering malformed documents/archives;
- attacker on an untrusted network;
- attacker with stolen account credentials or refresh token;
- malicious/compromised tenant member;
- malicious or compromised extension;
- malicious insider or compromised support/admin account;
- compromised dependency, build runner, package registry, or update channel;
- abusive tenant attempting to exhaust storage, bandwidth, or worker capacity.

### 7.2 STRIDE threat catalogue

| ID | STRIDE category | Threat | Example impact |
|---|---|---|---|
| TH-001 | Spoofing | Stolen access/refresh token impersonates a user/device | Unauthorized cloud access |
| TH-002 | Spoofing | Unverified device or peer claims to be a trusted GRID device | Unauthorized P2P transfer |
| TH-003 | Tampering | Local file changes between preview and destructive operation | Wrong file overwritten/deleted |
| TH-004 | Tampering | Sync replay or stale revision overwrites newer content | Data loss |
| TH-005 | Tampering | Malicious update/package changes app binary | Code execution |
| TH-006 | Repudiation | Missing operation or admin audit event | Action cannot be investigated |
| TH-007 | Information disclosure | Tenant A accesses Tenant B metadata/object/cache/backup | Customer data breach |
| TH-008 | Information disclosure | Sensitive filename/path/token appears in logs or telemetry | Privacy or credential leak |
| TH-009 | Information disclosure | Preview helper or plugin exfiltrates local files | Data theft |
| TH-010 | Denial of service | Archive bomb, huge image, pathological document | CPU/memory exhaustion |
| TH-011 | Denial of service | Sync/upload storm or abuse of public share endpoint | Service instability/cost increase |
| TH-012 | Elevation of privilege | Plugin or worker escapes its permission scope | Wider filesystem/cloud access |
| TH-013 | Elevation of privilege | IDOR/BOLA bypasses cloud object authorization | Cross-user or cross-tenant access |
| TH-014 | Elevation of privilege | Admin/support role used without approval or audit | Insider data access |
| TH-015 | Information disclosure | Device lost while refresh token or vault key remains accessible | Account or data compromise |
| TH-016 | Tampering | Cache key omits tenant ID or restores wrong tenant snapshot | Cross-tenant leakage |
| TH-017 | Spoofing | DNS/TLS or SSH host identity is not validated for connectors | Credential interception |
| TH-018 | Tampering | Automation rule triggers itself repeatedly or executes unsafe action | Unintended deletion/movement |
| TH-019 | Repudiation | Public share creation/revocation not recorded | Dispute and abuse investigation failure |
| TH-020 | Denial of service | Malicious filename/path exploits parser or UI rendering | Crash or application instability |

### 7.3 Threat treatment

Every threat must have:
- an owner;
- likelihood and impact assessment;
- mitigation/control;
- verification test;
- residual-risk decision;
- release gate or accepted exception.

Risk classification used in this document:

| Severity | Meaning | Release handling |
|---|---|---|
| Critical | Direct compromise of customer data, tenant boundary, signing keys, or broad remote code execution | Block release |
| High | Significant security/privacy impact with practical exploitation path | Block release unless formally accepted by accountable security owner with compensating controls |
| Medium | Limited impact or constrained exploitability | Fix before GA or track with approved remediation plan |
| Low | Minor defense-in-depth or hardening gap | Prioritize by risk and exposure |

## 8. Identity, authentication, and session security

### 8.1 Native application OAuth

- Native apps are public clients; never embed client secrets in application binaries.
- Use Authorization Code with PKCE (`S256`).
- Use system browser or supported platform authentication session instead of an embedded credential-capturing webview.
- Validate issuer, audience, signature, nonce/state, redirect URI, and token expiry according to the identity protocol.
- Use exact registered redirect URI patterns; avoid permissive wildcard redirects.
- Access tokens should be short-lived according to identity policy.
- Refresh tokens must rotate or be otherwise protected against replay according to provider capability.
- On refresh-token reuse detection or device revocation, revoke the session family/device as appropriate.
- Provide logout and remote device revocation.
- Re-authenticate for sensitive actions such as changing security settings, creating high-risk shares, or changing recovery material where required.

The exact identity provider and token lifetime are deployment decisions; do not hardcode assumed values into clients.

### 8.2 Token storage

| Platform | Protected storage baseline |
|---|---|
| Windows | Windows Credential Manager / DPAPI-backed protection |
| Linux | Desktop Secret Service or another supported OS credential store; no silent plaintext fallback |
| Android | Android Keystore-backed protection for locally stored secrets; use platform-supported secure storage |
| macOS | Keychain |

If a platform has no usable protected credential store, the application must document the fallback and assess the risk. Do not store refresh tokens or private keys in normal SQLite rows, app logs, or plaintext config files.

### 8.3 Device registration and revocation

- Register each installation as a distinct device record.
- Bind cloud operations to an authenticated user, tenant membership, and device/session state.
- Support device rename and revocation.
- Revocation must prevent new cloud API operations after server-side enforcement takes effect.
- Offline local files remain subject to local device/OS protection; revoking a cloud device cannot remotely erase arbitrary local files.
- If device-bound cryptographic keys are introduced, specify proof-of-possession, key backup, rotation, recovery, and revocation before relying on them.

### 8.4 Account recovery

Account recovery must not silently recover an E2EE key unless the cryptographic design explicitly supports it. Account authentication recovery and encrypted-content recovery are separate processes.

## 9. Authorization and tenant isolation

### 9.1 Authorization model

Every cloud request follows:

1. Authenticate the principal.
2. Validate session, token audience, expiry, and revocation status.
3. Resolve requested tenant membership from server-side records.
4. Resolve role and fine-grained permission for the action.
5. Validate resource ownership and parent/child relationship inside the same tenant.
6. Apply quota, lifecycle, and policy checks.
7. Execute operation under tenant-scoped database and storage context.
8. Record relevant audit events.
9. Return only authorized data.

The client-provided `tenant_id`, `node_id`, `device_id`, or `version_id` is never sufficient proof of permission.

### 9.2 Tenant isolation requirements

Tenant isolation applies to all tenant-owned resources:

- files and folders;
- object versions and multipart upload sessions;
- metadata and extracted properties;
- thumbnails, preview derivatives, and temporary files;
- search indexes and cursors;
- caches and CDN keys;
- sync roots, change logs, conflict records, and device state;
- shares and redemption handles;
- trash, tombstones, retention jobs, and purge;
- quota, usage, and billing/metering events;
- background jobs, queues, and worker scratch storage;
- backups, exports, and restore jobs;
- support and administrative access.

### 9.3 Database controls

For PostgreSQL or another relational database:

- include `tenant_id` on tenant-owned rows;
- use composite foreign keys to prevent cross-tenant parent/child references;
- parameterize all queries;
- enforce tenant scoping in service/repository methods;
- use Row-Level Security as defense in depth where appropriate;
- use application database roles that do not own protected tables and do not have RLS bypass;
- set tenant context inside each transaction using a server-controlled value;
- reset or transaction-scope tenant context when connections return to a pool;
- deny access when tenant context is missing or invalid;
- test RLS with the exact production connection pooler and application role.

RLS is not a substitute for authorization logic. A query that is logically wrong but happens to be filtered by one control is still a design defect that must be tested.

### 9.4 Object storage controls

- Object storage buckets/containers must be private by default.
- Object keys are generated by the server and are opaque.
- Use tenant namespace or tenant-specific storage isolation.
- Signed URLs are short-lived and scoped to a single object/part and HTTP method.
- Never expose long-lived bucket credentials to clients.
- Verify checksums and object metadata on upload completion.
- Restrict list operations; client applications should not list raw bucket prefixes.
- Isolate temporary upload, preview, and backup storage.
- Cache and CDN keys must include tenant scope or use isolated namespaces.
- Prevent public caching of private customer objects.

Shared physical storage is acceptable only when authorization, namespace separation, cryptographic controls, backup behavior, and cross-tenant tests prove the isolation model. Dedicated buckets, keys, or storage accounts may be an enterprise option.

### 9.5 Queue and worker isolation

Every background job must carry:
- tenant ID from a trusted service-side producer;
- actor/service identity;
- resource IDs;
- correlation/request ID;
- idempotency key where applicable;
- bounded operation scope and expiry.

Workers must not trust a tenant ID supplied by an untrusted client payload. Before processing, the worker revalidates the job signature/source, tenant/resource relationships, permission or delegated service authorization, and current resource state. Temporary files are tenant-scoped and cleaned up securely according to the storage medium's capabilities.

### 9.6 Cross-tenant security test matrix

| Test ID | Attempt | Expected result |
|---|---|---|
| TEN-001 | Tenant A lists Tenant B root | Denied; no data returned |
| TEN-002 | Tenant A reads Tenant B node ID | Denied or consistently concealed |
| TEN-003 | Tenant A changes node parent to Tenant B folder | Rejected by API and database constraints |
| TEN-004 | Tenant A requests Tenant B version download | No signed URL issued |
| TEN-005 | Tenant A reads Tenant B thumbnail/cache object | Denied; no cache namespace collision |
| TEN-006 | Tenant A searches Tenant B filename | No result or existence disclosure |
| TEN-007 | Tenant A commits a cursor from Tenant B | Rejected |
| TEN-008 | Worker processes job with forged tenant context | Job rejected and audited |
| TEN-009 | Tenant A restores Tenant B backup | Rejected |
| TEN-010 | Support user accesses tenant content without approved ticket/grant | Denied and audited |
| TEN-011 | Tenant A reads Tenant B quota/usage/audit | Denied |
| TEN-012 | Share redemption attempts to access a different node | Denied; share scope unchanged |

## 10. Cryptographic architecture

### 10.1 Cryptographic policy

- Use maintained, reviewed cryptographic libraries.
- Do not implement algorithms or protocols from scratch.
- Use OS cryptographic APIs or vetted libraries where appropriate.
- Generate keys and nonces with cryptographically secure random number generators.
- Use authenticated encryption (AEAD) for encrypted file content and metadata.
- Never reuse a nonce with the same key where the selected AEAD construction forbids it.
- Separate encryption, authentication, key derivation, and signing purposes.
- Document algorithm, mode, key length, nonce/IV format, tag length, KDF parameters, and versioning in the crypto profile.
- Define a key-rotation and algorithm-migration process before production launch.
- Do not use a plain fast hash for password storage.

### 10.2 Proposed cryptographic building blocks

These are candidate choices for a security-reviewed implementation, not permission to hardcode cryptographic behavior without a protocol design:

| Purpose | Candidate | Conditions |
|---|---|---|
| Transport | TLS 1.3 preferred; TLS 1.2 where compatibility requires | Modern configuration, certificate validation, no downgrade |
| File/data encryption | AES-256-GCM or ChaCha20-Poly1305 | AEAD; reviewed nonce handling and format version |
| Password-based KDF | Argon2id | Parameters benchmarked on minimum devices; per-vault salt |
| Integrity fingerprint | SHA-256 | File identity/content check, not authentication by itself |
| Public-key operations | Reviewed platform/library implementation | Algorithm selection and key lifecycle must be designed |
| Random values | OS CSPRNG / vetted cryptographic RNG | No application PRNG for secrets |

Do not store encryption keys in the database, logs, crash reports, telemetry, or source control. A hash such as SHA-256 does not replace a MAC or authenticated encryption.

### 10.3 Key hierarchy

Use envelope encryption where appropriate:

```text
OS Protected Store / Cloud KMS / User Recovery Material
                      |
                      v
              Key Encryption Key (KEK)
                      |
              wraps / unwraps
                      |
                      v
              Data Encryption Key (DEK)
                      |
              encrypts
                      |
                      v
          File content / encrypted metadata
```

Rules:
- KEK and DEK have separate purposes.
- Prefer one DEK per file or object version, or a reviewed data-key strategy with a clear rotation boundary.
- Store only wrapped DEKs or key references with ciphertext.
- Use authenticated associated data (AAD) to bind ciphertext to the expected object/version/context where appropriate.
- AAD must not be treated as secret.
- Key rotation should permit rewrapping a DEK without re-encrypting all content where the design supports it.
- Key compromise response must define revocation, re-encryption, notification, and recovery.

### 10.4 Nonce and chunking design

Large files may require chunked encryption and resumable transfer. Do not improvise a nonce scheme.

A production file format must define:
- format version and algorithm identifier;
- unique nonce derivation or allocation per chunk;
- chunk index and ordering authentication;
- file-level metadata authentication;
- finalization marker and complete-file verification;
- prevention of chunk substitution, reordering, truncation, or replay;
- safe behavior after interrupted writes;
- migration to future crypto profiles.

The design must be independently reviewed and fuzz/tested before use for customer data. Reusing the same key/nonce pair is a critical failure.

### 10.5 Local database encryption

SQLite database encryption is a separate design from vault encryption.

Before choosing SQLCipher or another encrypted SQLite variant, validate:
- supported builds and license terms;
- platform integration;
- key storage and recovery;
- WAL/journal behavior;
- backup/restore;
- database migration;
- performance and memory pressure;
- crash behavior.

OS disk encryption and filesystem permissions help protect a device at rest, but they do not protect data from malware or a process running as the logged-in user. The product must communicate this boundary accurately.

## 11. GRID Vault security design

### 11.1 Security boundary

GRID Vault is a local encrypted storage feature. Hiding a directory or removing it from the file browser is not encryption.

### 11.2 Requirements

- Encrypt file content using an approved AEAD profile.
- Protect the vault master/KEK using platform secure storage or a user-derived recovery model.
- Use a password KDF designed for password hashing/key derivation when password input is used.
- Provide a clear recovery key or recovery process with explicit data-loss warning.
- Encrypt sensitive vault metadata where feasible, including names and structure if the threat model requires it.
- Lock after configured inactivity and when the user explicitly locks it.
- Do not automatically unlock solely because the app process restarts unless the platform key policy and user setting explicitly permit it.
- Avoid writing plaintext previews or thumbnails outside the vault without clear user consent and cache-protection policy.
- Use temporary files carefully; ensure the app does not leave plaintext copies in common temp/download directories.
- Exclude vault contents from cloud sync by default until a separately reviewed vault-sync design exists.
- Support interruption-safe write and integrity verification.
- Record unlock attempts only as minimal security events; do not log passwords or derived keys.

### 11.3 Locking and memory

- Clear references to key material as soon as practical after lock.
- Avoid unnecessary key copies and long-lived plaintext buffers.
- Recognize that guaranteed zeroization may be constrained by language runtime, OS paging, crash dumps, and hardware behavior.
- Do not claim perfect memory erasure.
- Use platform APIs and Rust zeroization facilities where appropriate, followed by review of actual memory handling.
- When locked, do not expose file content through preview cache, search snippets, recent-file list, or notifications unless the product has an explicitly accepted disclosure model.

### 11.4 Recovery trade-offs

Possible recovery models:
- user-held recovery key;
- trusted device recovery;
- service-assisted recovery for managed encryption;
- organization-managed key/recovery policy.

These models are not interchangeable. If the service has enough information to recover vault plaintext, the service must not be described as zero-knowledge or E2EE.

## 12. GRID Private Cloud encryption models

### 12.1 Managed encryption at rest — proposed initial cloud baseline

- TLS for transport.
- Server-side encryption at rest for object storage, databases, and backups.
- Key management through an approved KMS or equivalent service.
- Restricted service identities and privileged access.
- Audit for key administration and customer-content access.
- Documented server-side processing, recovery, and support access boundaries.

Under this model, authorized GRID service components may be able to process file content for functions such as preview, indexing, thumbnails, or recovery. This must be disclosed accurately.

### 12.2 End-to-end encrypted areas — later capability

E2EE must be a separately specified product capability.

Requirements:
- encryption and decryption occur on authorized client devices;
- the service stores ciphertext and cannot obtain the content decryption key;
- key enrollment, device addition, revocation, recovery, sharing, and group access are formally designed;
- metadata leakage (names, sizes, hierarchy, timing, access patterns) is documented;
- cloud-side preview, indexing, content search, and malware scanning may be limited or unavailable;
- recovery must not silently create service escrow inconsistent with the E2EE claim;
- independent design and implementation review is required.

Do not expose a selectable `e2ee` mode in production UI or API until the entire key lifecycle is implemented and reviewed.

### 12.3 Key management controls

- Separate production keys by environment and purpose.
- Restrict KMS access to workload identities.
- Use key policies and grants with least privilege.
- Audit create, disable, rotate, export, decrypt, and policy-change events where the KMS supports them.
- Never export plaintext KMS master keys to application containers or developer workstations.
- Define rotation, revocation, backup, and disaster recovery.
- Use tenant-specific key context or per-tenant keys if supported and commercially viable; document the actual isolation guarantee.
- Emergency key access requires approval, time bound, and audit.

## 13. File access, operations, and local filesystem safety

### 13.1 Permission model

- Access only files/locations granted by the OS or explicitly selected by the user.
- Do not request broad filesystem access when a narrower scope is sufficient.
- Revalidate permission and file identity immediately before destructive actions.
- Handle permission revocation and removable media disconnection as normal runtime states.
- Do not infer authorization from a previously indexed path.
- On Android, use Storage Access Framework or supported media APIs; do not bypass scoped storage.
- On macOS, maintain security-scoped access/bookmark lifecycle.
- On Linux, respect sandbox portals and user-selected locations.
- On Windows, respect ACLs, UAC boundaries, and protected-folder restrictions.

### 13.2 Path traversal and symlink safety

- Normalize and validate provider-specific paths before use.
- Prevent traversal outside the intended destination/scope.
- Do not trust filename extensions or MIME hints.
- Resolve symlinks/reparse points carefully and define whether operations follow or preserve them.
- Detect path races and revalidate the target identity after resolution and before mutation.
- Where available, use directory handles and no-follow/relative operations instead of string concatenation.
- Prevent archive extraction from writing outside the user-selected extraction directory.
- Ensure case-folding and Unicode normalization do not introduce path collisions.

### 13.3 TOCTOU protection

For copy, move, overwrite, and delete:
1. Resolve the provider object and capture identity/version metadata.
2. Display preview/impact.
3. Re-open or re-resolve the object at execution time.
4. Compare identity and expected state.
5. Stop or request confirmation if the target changed.
6. Execute through provider-safe APIs.
7. Verify final state.
8. Record outcome and recovery options.

A prior successful index scan does not authorize a later destructive action.

### 13.4 Delete and overwrite safety

- Prefer OS trash or GRID quarantine.
- Distinguish trash from permanent deletion.
- Require explicit confirmation for irreversible deletion.
- Show number of items and total size for batch destructive actions.
- Never claim secure erasure unless the underlying storage technology and procedure can substantiate it.
- Do not silently overwrite when a name conflict occurs.
- Recovery/undo is best-effort and must disclose partial or unsupported cases.

## 14. Indexing, metadata, cache, and privacy

### 14.1 Local indexing

- Index only user-selected or clearly configured scopes.
- Provide pause, exclude, clear, and rebuild controls.
- Keep index local by default.
- Do not upload local index, filenames, extracted text, tags, or workspace notes automatically.
- Separate filesystem timestamps from GRID observation times.
- Mark stale or inaccessible records rather than implying current access.
- Treat hashes, file names, tags, and paths as confidential metadata.

### 14.2 Preview and thumbnail cache

- Cache files only in app-controlled cache locations with appropriate OS permissions.
- Cache must be rebuildable and bounded by size/age policy.
- Avoid caching decrypted vault content outside the vault boundary.
- Avoid globally shared cache keys for tenant content.
- Cloud cache keys must include tenant/object/version scope.
- Use authenticated metadata and access checks before serving private derivatives.
- Clear or expire cache on logout, tenant membership revocation, share revocation, object deletion, and policy changes as appropriate.
- Do not rely solely on client cache deletion to revoke cloud authorization.

### 14.3 Telemetry

Telemetry is disabled or minimized by default according to the approved product privacy policy.

Allowed operational fields may include:
- app version and platform;
- coarse performance measurements;
- non-sensitive error codes;
- feature usage counters without file names/content;
- request IDs and sanitized correlation fields.

Forbidden telemetry includes:
- file content;
- passwords, tokens, encryption keys;
- signed URLs and share tokens;
- raw local absolute paths;
- full filenames or folder names unless the user explicitly attaches a diagnostic file containing them;
- extracted document text;
- vault content or key state.

Diagnostic export must be user initiated, previewable where practical, and allow the user to redact data.

## 15. Parser, preview, archive, and processing security

### 15.1 Treat files as hostile input

Any file received from local storage, network share, cloud, peer device, email download, archive, or extension is untrusted until safely parsed.

### 15.2 Parser isolation

For complex parsers and codecs:
- prefer maintained libraries;
- consider a separate helper process or OS sandbox;
- restrict filesystem access to the input and approved temporary/output locations;
- deny network access unless a documented feature requires it;
- set CPU, memory, wall-clock, recursion, page-count, frame-count, and pixel-count limits;
- enforce archive decompression ratio and extracted-byte limits;
- validate file signatures in addition to extension/MIME hints;
- treat malformed metadata and embedded content as adversarial;
- avoid loading entire large files into memory;
- terminate helpers that exceed limits and report a safe error.

### 15.3 Active content

Preview must not execute:
- scripts or code;
- macros;
- embedded executable content;
- external references or remote templates;
- automatic media/URL fetches;
- shell commands or custom protocol handlers without explicit user action.

Code preview is text rendering, not code execution.

### 15.4 Archive safety

- Reject absolute paths and `..` traversal entries.
- Reject or safely handle symlink/hardlink entries.
- Prevent overwrite outside the destination root.
- Limit total extracted bytes, file count, nesting depth, and compression ratio.
- Detect duplicate/case-colliding destination names.
- Offer preview of archive contents before extraction.
- Use temporary staging and verify successful completion before moving outputs into final destination.
- Never automatically execute extracted content.

### 15.5 PDF, Office, image, video, and 3D

- Disable script/macro execution.
- Avoid remote resource loading.
- Limit decompression and rendering dimensions.
- Isolate risky format handlers.
- Keep output files separate from source files.
- Verify library licensing and vulnerability status.
- Document per-format support and known limitations.

## 16. Automation engine security

### 16.1 Rule execution model

Automation is a constrained trigger-condition-action engine. It is not a general-purpose shell or script runner.

### 16.2 Required controls

- Each rule declares folder/provider scope.
- Each action declares required permissions.
- Dry-run/preview is available before enabling high-impact rules.
- Destructive actions require policy-based confirmation or a deliberately configured safe workflow.
- Upload/sync actions cannot bypass sync roots and explicit consent.
- Rule execution has resource/time/concurrency limits.
- Rules cannot access locations outside granted scopes.
- Use idempotency and loop detection.
- Pause/disable controls must take effect promptly.
- Each run records per-item success/failure/skipped status.
- Changes to rules are auditable.
- No arbitrary shell, PowerShell, AppleScript, JavaScript, or Python execution is enabled by default.

### 16.3 High-risk action controls

High-risk actions include permanent deletion, broad recursive moves, overwrite, metadata removal, cloud upload, and share creation. These should require:
- explicit user enablement;
- preview;
- scoped target and count/size limit;
- execution log;
- cancellation where possible;
- safe recovery path where supported.

## 17. Plugin and extension security

The plugin ecosystem is deferred until a sandbox and permission model are validated.

### 17.1 Extension trust model

- Treat every extension as untrusted code, including signed packages.
- Require a manifest with publisher identity, version, API compatibility, and declared permissions.
- Verify package integrity and signature before installation/update.
- Require user/admin approval for filesystem and network permissions.
- Do not load extensions into the privileged core process by default.
- Use process isolation or platform sandboxing with resource limits.
- Provide disable, revoke, and uninstall.
- Audit extension install, update, permission change, and removal.
- Prevent extensions from retrieving cloud refresh tokens or vault keys directly.

### 17.2 Permission examples

| Permission | Meaning |
|---|---|
| `files.read.selected` | Read user-selected files |
| `files.write.selected` | Write outputs to selected destinations |
| `files.read.scope` | Read within explicitly granted provider scope |
| `network.connect` | Network access to declared endpoints |
| `metadata.read` | Read approved metadata |
| `workflow.action.register` | Register an action in automation builder |
| `storage.provider.register` | Register an external provider adapter |

Permissions must be narrowly scoped and revocable. A general `full_access` permission should not be the default.

## 18. P2P and GRID Instant Share security

### 18.1 Local device-to-device transfer

- Pair devices through an explicit user action (e.g. QR or short-lived pairing code).
- Authenticate both endpoints; do not trust LAN presence or IP address.
- Use ephemeral session keys and authenticated encryption.
- Bind the session to the selected file list and transfer direction.
- Show peer identity and requested transfer details before accepting.
- Use short pairing expiry, replay protection, and rate limits.
- Do not expose an open file server on all interfaces by default.
- Require explicit firewall/network binding choices where platform allows.
- Verify content integrity after transfer.
- Revoke pairing/session when transfer completes or expires.

### 18.2 Remote transfer and relay

- Direct connectivity may fail behind NAT, carrier-grade NAT, firewalls, and enterprise network policy.
- Relay service is a separate trust and cost boundary.
- Authenticate devices and authorize every transfer session.
- Relay must not obtain plaintext if the selected transfer mode promises end-to-end encryption.
- Relay logs must not contain file content or long-lived capability secrets.
- Enforce bandwidth, connection, size, and duration limits.
- Clearly distinguish direct transfer from relay-assisted transfer in diagnostics and service terms.

### 18.3 Public share capability

- Generate high-entropy unguessable tokens.
- Store token hashes where practical; return raw token only at creation.
- Redeem token through POST body, not query string.
- Create a short-lived, narrowly scoped redemption handle.
- Bind redemption to one share/resource and allowed action.
- Enforce expiry, revocation, password, recipient policy, and download limit server-side.
- Rate-limit guessing and brute-force attempts.
- Prevent token leakage through referrer, analytics, logs, browser history, and crash reports.
- Use `Cache-Control: no-store` for sensitive share redemption and transfer authorization responses.
- Re-check share status before each download grant.

## 19. Cloud API and service security

### 19.1 API gateway

- Enforce HTTPS, request size limits, timeouts, and rate limits.
- Normalize/validate headers and reject ambiguous or malformed requests.
- Apply authentication before protected resource access.
- Avoid leaking internal service errors.
- Generate correlation IDs.
- Protect against request smuggling and unsafe proxy behavior through gateway configuration and testing.
- Restrict CORS to known web origins if a browser-based web surface is later introduced; native clients do not need permissive CORS.

### 19.2 Service-to-service authentication

- Use workload identities or short-lived service credentials.
- Avoid static credentials in source code or container images.
- Use mTLS or signed service identity where justified by deployment architecture.
- Separate roles for API, workers, backup, monitoring, and support tools.
- Restrict service network paths with least privilege.
- Rotate secrets and revoke compromised identities.

### 19.3 Database controls

- Use least-privilege database roles.
- Separate schema migration role from runtime service role.
- Use parameterized queries.
- Use tenant-scoped repositories and composite constraints.
- Use RLS as an additional boundary if PostgreSQL is selected.
- Prevent runtime application role from owning tables or bypassing RLS.
- Keep database private to application networks; no public database ingress.
- Encrypt backups and verify restore permissions.
- Monitor slow queries and abnormal export patterns.

### 19.4 Object storage controls

- Private buckets/containers by default.
- Public ACLs disabled unless a separate reviewed public-share design explicitly requires a narrowly scoped edge.
- Short-lived presigned transfer URLs.
- Scope URL to one method, object/part, and expiry.
- Do not log signed URLs.
- Validate checksums and content size.
- Lifecycle clean-up for incomplete multipart uploads.
- Separate active content, derivatives, temporary content, and backup namespaces.
- Use tenant-scoped cache and storage namespaces.
- Restrict delete, retention bypass, and bucket policy changes to separate privileged roles.

### 19.5 Background workers

- Revalidate tenant/resource context before processing.
- Use idempotent handlers.
- Apply retries with backoff and dead-letter handling.
- Limit concurrency and per-tenant job throughput.
- Treat payload metadata and object contents as untrusted.
- Run parser/thumbnail workers with restricted permissions and no unnecessary network access.
- Delete scratch files according to platform/storage capabilities.
- Record actor, tenant, job ID, outcome, and error code without logging content or secrets.

## 20. Secure build, supply chain, and release

### 20.1 Source control

- Protect main/release branches.
- Require reviewed pull requests for security-sensitive code.
- Require status checks and signed/reviewed release tags.
- Apply least privilege to repository tokens and CI identities.
- Do not commit secrets, production data, signing keys, or customer files.
- Use secret scanning on commits and repositories.
- Review dependency and license changes.

### 20.2 CI security gates

Recommended pipeline:

```text
Commit / Pull Request
        |
        v
Formatting + Unit Tests
        |
        v
SAST + Secret Scanning
        |
        v
Dependency / License / Container Scanning
        |
        v
Build + SBOM + Artifact Provenance
        |
        v
Integration + Fuzz + Security Tests
        |
        v
Artifact Signing
        |
        v
Staging Deployment + Smoke Tests
        |
        v
Release Approval
        |
        v
Production Rollout + Monitoring
```

The exact tools may vary. The security outcomes required are:
- static analysis;
- secret scanning;
- software composition analysis;
- license inventory;
- container/image scanning for cloud services;
- fuzzing for parsers, archive handlers, and protocol decoders;
- unit/integration/security regression tests;
- SBOM generation;
- artifact integrity/provenance;
- signing and signature verification.

### 20.3 Dependency management

- Pin and review dependencies according to ecosystem best practices.
- Prefer maintained projects with clear security response processes.
- Track transitive dependencies.
- Monitor advisories and remove unmaintained/high-risk libraries.
- Review native codecs and document libraries for license, update, and vulnerability status.
- Define a response SLA by vulnerability severity.
- Do not blindly auto-update production dependencies without test and review.

### 20.4 Signing and update security

| Platform | Required controls |
|---|---|
| Windows | Authenticode/code signing; trusted installer/update signature validation |
| Linux | Signed repository/package metadata where applicable; verify Flatpak/source and package provenance |
| Android | App signing; secure update through official distribution channel; protect signing keys |
| macOS | Developer ID signing/notarization or approved store signing; hardened runtime where applicable |

Update requirements:
- verify signature before applying update;
- reject downgrade to a known-vulnerable version unless a controlled recovery procedure authorizes it;
- protect update metadata and delivery channel;
- keep signing keys in controlled signing infrastructure or HSM-backed service where practical;
- separate development, staging, and production signing identities;
- log release provenance and artifact digest;
- support emergency update/revocation process.

### 20.5 Build reproducibility

Where practical:
- produce reproducible builds for core components;
- record compiler/toolchain versions;
- pin build images and dependencies;
- retain build logs and artifact hashes;
- restrict CI runner permissions;
- isolate signing from ordinary build jobs;
- do not expose production credentials to untrusted pull-request builds.

## 21. Native platform security controls

### 21.1 Windows

- Respect NTFS ACLs, UAC, protected folders, and file locks.
- Use OS credential protection for secrets.
- Sign installers and executable binaries.
- Use supported Win32/Windows APIs rather than privilege escalation workarounds.
- Protect updater and helper-process communication.
- Do not assume administrator rights.
- Treat network shares and removable volumes as untrusted providers.
- Consider application control/Defender compatibility and do not disable OS security features.

### 21.2 Linux

- Use GIO and desktop portals for user-mediated access where appropriate.
- Respect Flatpak sandbox permissions and document filesystem access.
- Do not assume a Secret Service daemon is always available; provide a safe, explicit fallback policy.
- Use package/repository signing and verify downloaded artifacts.
- Limit D-Bus access to required interfaces.
- Do not run the application as root to work around permission problems.
- Test GNOME and KDE behavior, including file portals and keyring providers.

### 21.3 Android

- Use Storage Access Framework and user-granted URI permissions.
- Do not bypass scoped storage or request broad permissions without a justified feature need.
- Store secrets with Keystore-backed protection.
- Use WorkManager for deferrable jobs and foreground services only where policy permits and user visibility is required.
- Protect exported activities, services, receivers, and content providers with least privilege.
- Validate deep links and intent extras.
- Use network security configuration and certificate validation; do not trust user-installed CAs for sensitive production traffic unless explicitly intended.
- Avoid clipboard monitoring and unrestricted background access.
- Keep app signing keys protected and separate from development keys.

### 21.4 macOS

- Use sandboxing and security-scoped bookmarks where applicable.
- Store credentials in Keychain.
- Sign and notarize distributed builds.
- Use hardened runtime and appropriate entitlements.
- Keep entitlements minimal.
- Revalidate file access after bookmark resolution and handle stale bookmarks.
- Avoid broad Full Disk Access requests unless a clearly justified feature requires them.

## 22. Logging, monitoring, and audit

### 22.1 Logging rules

Logs must be structured, access-controlled, and redacted.

Never log:
- access/refresh tokens;
- passwords or recovery phrases;
- private keys, DEKs, KEKs, or unwrapped key material;
- signed upload/download URLs;
- raw share tokens or redemption handles;
- file contents or extracted document text;
- unnecessary full file paths and filenames;
- database credentials or raw SQL bind parameters containing sensitive data.

### 22.2 Security events to audit

- login success/failure and suspicious session activity;
- device registration and revocation;
- tenant membership and role changes;
- upload/download grant creation and failure;
- file share creation, redemption, revocation, and expiry;
- delete, restore, and permanent purge;
- sync conflict resolution;
- quota/policy modification;
- support/admin access attempts and approvals;
- KMS/key policy changes;
- signing key and release actions;
- privileged changes to backup/restore configuration.

### 22.3 Monitoring signals

- authentication failure and token refresh anomalies;
- unusual device/IP changes;
- cross-tenant authorization denials;
- repeated IDOR/BOLA probing;
- high-rate share redemption failures;
- quota bypass attempts;
- upload hash mismatch;
- abnormal egress/relay usage;
- parser crash/timeout and resource limit events;
- worker retry/dead-letter growth;
- unusual admin/support access;
- update signature verification failures.

Alert thresholds must be tuned with real service behavior to reduce alert fatigue while preserving coverage.

## 23. Backup, recovery, and disaster security

- Backups are confidential copies of customer data and require equivalent access controls.
- Encrypt backups and isolate backup credentials from production runtime identities.
- Use immutable or protected backup controls where supported.
- Define RPO/RTO before cloud general availability.
- Test full restore and tenant-scoped restore.
- Validate tenant identity on every object and metadata record restored.
- Prevent restore into a different tenant by default.
- Audit backup read, export, and restore operations.
- Document retention and deletion propagation to backups.
- Protect local SQLite backups and do not copy a live database without a coordinated backup procedure.
- Ensure restored systems rotate or invalidate credentials and sessions where required.

## 24. Support and administrator access

### 24.1 Default policy

GRID support and administrators must not have routine access to customer file contents.

### 24.2 Break-glass access

When privileged access is exceptionally required:
1. a support/security ticket or incident reference is recorded;
2. access request states tenant, purpose, data scope, and requested duration;
3. approval is provided by an authorized role separate from the requester where feasible;
4. access is time-limited and least-privilege;
5. customer notification/consent is obtained where contract and incident circumstances allow;
6. every action is audited;
7. access expires automatically;
8. post-access review confirms the purpose and scope.

Emergency access must not create a persistent bypass or reusable credential.

### 24.3 Support diagnostics

- Ask users to export diagnostics explicitly.
- Allow preview/redaction where practical.
- Exclude file contents, tokens, keys, signed URLs, and raw paths by default.
- Support must not request passwords, vault recovery phrases, or unwrapped encryption keys.

## 25. Incident response

### 25.1 Incident categories

- suspected account/session compromise;
- device theft or loss;
- cross-tenant data exposure;
- unauthorized share access;
- malicious update or dependency;
- cryptographic key compromise;
- data corruption or integrity failure;
- service denial of service;
- insider/support misuse;
- lost or compromised signing key.

### 25.2 Response lifecycle

1. Detect and validate.
2. Classify severity and affected assets/tenants.
3. Contain credentials, devices, services, shares, or keys.
4. Preserve forensic evidence and audit logs.
5. Determine scope and data impact.
6. Eradicate root cause and patch.
7. Recover from trusted artifacts/backups.
8. Validate tenant integrity and key state.
9. Notify affected parties and authorities when required by applicable obligations.
10. Perform post-incident review and update threat model/tests.

### 25.3 Prepared response capabilities

Before cloud launch, GRID must have:
- named incident owner and escalation contacts;
- a process to revoke sessions/devices and share tokens;
- a process to rotate/revoke service credentials and encryption keys;
- backup restoration procedure;
- customer-impact assessment procedure;
- evidence retention and access policy;
- vulnerability disclosure/security contact process;
- post-incident remediation tracking.

Do not promise a fixed notification deadline in product documentation until legal obligations, contracts, target markets, and incident process are approved.

## 26. Security testing and assurance

### 26.1 Security testing matrix

| Test area | Examples | Release gate |
|---|---|---|
| Static analysis | Rust/C#/Kotlin/Swift and infrastructure code scans | CI on every change |
| Secret scanning | Repository, history, CI artifacts | CI and periodic scan |
| Dependency/SBOM | CVE and license inventory | CI and release |
| Fuzzing | Archive, image, PDF, metadata, parser, sync payload parsers | Continuous for high-risk parsers |
| Local filesystem | Symlink, path traversal, TOCTOU, permission revocation | MVP gate |
| Native app | Deep-link/intent/exported component review, sandbox/entitlement review | Per-platform release |
| API authorization | IDOR/BOLA, role escalation, tenant access | Cloud beta and GA |
| Database isolation | RLS bypass, composite FK, pooled-connection context | Cloud beta and GA |
| Object storage | Signed URL scope/expiry, object key guessing, bucket policy | Cloud beta and GA |
| Sync | Replay, stale cursor, conflict, crash/retry, cross-tenant manifest | Cloud beta and GA |
| Sharing | Token brute force, expiry, revocation, redemption leakage | Cloud beta and GA |
| Supply chain | Signing, provenance, artifact tampering, updater downgrade | Release gate |
| Recovery | Backup restore, tenant scoped restore, local DB rebuild | Relevant feature release |
| Penetration test | External assessment of client/API/cloud deployment | Before cloud GA |

### 26.2 Required test environments

- development: synthetic data only;
- staging: synthetic or explicitly approved masked data;
- production: real customer data with restricted access and monitoring.

Production data must not be copied into development or staging without a formally approved, minimized, and protected process.

### 26.3 Security acceptance

A release candidate must have:
- no unresolved critical security finding;
- no unresolved high-severity issue without formally approved exception and compensating controls;
- passing authorization and permission tests;
- reviewed dependency/SBOM results;
- verified installer/update signatures;
- threat model updated for changed features;
- security test evidence linked to release candidate.

For GRID Private Cloud GA, independent penetration testing and cross-tenant isolation assessment are mandatory.

## 27. Security release gates by product phase

### Phase 0 — Architecture validation

Required:
- local permission PoC for each platform;
- Shared Core FFI memory/thread-safety review;
- parser/preview isolation prototype;
- local credential store integration;
- cloud identity and tenant authorization PoC;
- RLS and object storage namespace isolation PoC;
- key lifecycle design review.

Exit criteria:
- no architectural assumption requires bypassing OS security;
- tenant context is server-controlled;
- key storage options are viable on every target platform;
- threat model includes all data and trust boundaries.

### Phase 1 — Local-first MVP

Required:
- file operation TOCTOU/path traversal protection;
- safe delete/overwrite behavior;
- local database permissions and migration recovery;
- safe text/code/archive preview;
- dependency scanning and SBOM;
- signed installers/updates;
- secret-safe logging;
- automated test coverage for file permission edge cases.

Cloud service is not required for MVP.

### Phase 2 — Productivity differentiators

Required before enabling each feature:
- automation permission scope, dry-run, loop prevention, and audit;
- vault cryptographic design and recovery review;
- preview parser sandbox/resource limits;
- metadata sanitizer test corpus and original-file preservation;
- P2P pairing and authenticated transfer review;
- no silent upload from rules or background processing.

### Phase 3 — GRID Private Cloud beta

Required:
- OAuth PKCE and device lifecycle;
- server-side authorization on every endpoint;
- tenant-scoped relational and object storage;
- queue/worker tenant context enforcement;
- signed upload/download grants;
- quota race protection and abuse controls;
- sync replay/conflict protection;
- share capability expiry/revocation;
- audit, backup, restore, and incident process.

### Phase 3 — GRID Private Cloud general availability

Additional mandatory gates:
- independent penetration test;
- cross-tenant isolation assessment;
- successful tenant-scoped backup/restore exercise;
- key management and privileged access review;
- production monitoring and on-call response;
- security incident tabletop exercise;
- documented retention/deletion behavior;
- no unresolved critical or unapproved high-severity findings.

### Phase 4 — Advanced ecosystem

Before plugin marketplace, remote relay expansion, collaboration, or advanced connectors:
- plugin sandbox and permissions validated;
- peer identity and relay threat models reviewed;
- per-provider credential storage and revocation implemented;
- operational abuse and cost protections tested.

## 28. Security requirements traceability

| SRS/Architecture requirement | Security architecture section |
|---|---|
| FR-SEC-001 to FR-SEC-005 | Sections 10–14 |
| FR-CLOUD-003 to FR-CLOUD-012 | Sections 9, 12, 18–25 |
| FR-AUTO-001 to FR-AUTO-010 | Section 16 |
| FR-PREV-001 to FR-PREV-013 | Section 15 |
| FR-EXT-001 to FR-EXT-005 | Section 17 |
| FR-CONN-001 to FR-CONN-005 | Section 18 |
| NFR-SEC-001 to NFR-SEC-008 | Sections 8–10, 19–27 |
| NFR-PRIV-001 to NFR-PRIV-005 | Sections 13–14, 22 |
| BR-001 to BR-015 | Sections 3, 9, 13–18 |

## 29. Open security decisions

These decisions require owner, rationale, and review evidence before the relevant feature ships:

1. Identity provider, OAuth scopes, access token lifetime, refresh rotation, MFA, and account recovery.
2. Device identity and whether device public-key proof-of-possession is required.
3. Local database encryption: OS disk protection only or application-level encrypted SQLite.
4. GRID Vault file format, chunking, nonce strategy, metadata protection, and recovery model.
5. Exact cryptographic profile and library for local vault and cloud object encryption.
6. Whether GRID Private Cloud initially offers managed encryption at rest only.
7. Whether/when E2EE storage areas are developed.
8. Tenant-specific KMS key strategy and key rotation/compromise response.
9. Support break-glass approval and customer-notification policy.
10. Telemetry defaults, data fields, retention, and diagnostic export.
11. Parser helper process/sandbox implementation per platform.
12. Plugin sandbox model and marketplace review policy.
13. P2P pairing protocol, relay trust model, and session key lifecycle.
14. Security response SLA and vulnerability disclosure policy.
15. Data residency, backup region, retention, and deletion obligations for target markets.
16. Minimum supported OS versions and security update support window.

## 30. Definition of security readiness

The security architecture is ready for implementation when:

- assets, trust boundaries, and threat actors are reviewed;
- high-risk threats have owners and mitigations;
- local permission and filesystem safety requirements are mapped to platform APIs;
- cryptographic profiles and key lifecycles are specified for each feature that uses encryption;
- vault recovery behavior is approved;
- cloud authentication and tenant authorization are defined;
- tenant isolation applies to metadata, objects, caches, queues, backups, and support operations;
- API and database authorization tests are automated;
- parser/preview sandbox strategy is validated;
- automation and extension permission models are defined before enabling them;
- secure build, signing, update, and dependency processes are operational;
- incident response and recovery are tested before cloud GA.

---

## Appendix A — Minimum security checklist for every feature

Before a feature is marked ready, answer:

1. What assets does it access or create?
2. Which trust boundary does the data cross?
3. What permissions are required, and can they be narrower?
4. Can a malicious file, user, tenant, provider, or plugin abuse it?
5. Does it expose filenames, paths, metadata, tokens, or key material?
6. Does it modify or delete original data?
7. Is there a preview, confirmation, rollback, or recovery path?
8. Does it upload or share content? Where is explicit consent captured?
9. Are tenant, user, device, and resource authorization rechecked server-side?
10. What is logged, and what is deliberately excluded from logs?
11. What happens offline, on interruption, or after permission revocation?
12. Which tests demonstrate the security behavior?

## Appendix B — Non-negotiable security invariants

- Local file management does not require cloud availability.
- No file is uploaded without explicit user selection or configured sync/share scope.
- Indexed paths and IDs are not proof of current permission.
- Every destructive local operation revalidates target identity and state.
- Every cloud operation is authenticated and authorized on the server.
- Tenant IDs and object IDs are not authorization credentials.
- Tenant isolation covers object storage, cache, search, jobs, backups, restore, and support access.
- Raw secrets and plaintext encryption keys never enter logs or ordinary databases.
- Signed URLs and share capability tokens are treated as secrets.
- Untrusted files are parsed with resource limits and appropriate isolation.
- Automation cannot run arbitrary scripts by default.
- Extensions are untrusted and require permission isolation.
- E2EE is not claimed until its complete key lifecycle is implemented and reviewed.
- Secure deletion, universal recovery, and universal format support are not promised.
- AI services and AI data stores are outside initial release scope.
