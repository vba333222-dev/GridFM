# ADR-0008: Crypto Strategy

| Field | Value |
|---|---|
| ADR ID | ADR-0008 |
| Title | Crypto Strategy |
| Product | GRID File Manager |
| Status | Proposed |
| Date | 2026-11-14 |
| Decision owners | Product Owner and Technical Lead |
| Related ADRs | ADR-0002 Rust Shared Core; ADR-0003 FFI Integration; ADR-0004 Local Database; ADR-0005 File Provider Abstraction; ADR-0007 Preview Engine |
| Related documents | Product Blueprint; MVP-Scope.md; SRS.md; Technical Architecture; Database Design; Security Architecture; Platform-Support-Matrix.md; AGENTS.md |

> **Status note:** This ADR establishes the cryptographic design principles, key-management boundaries, and feature separation. It does not authorize GRID Vault or E2EE implementation in MVP. Concrete algorithm/library versions and parameter values require security review, PoC, and approval before production use.

---

## 1. Context

GRID File Manager is local-first and privacy-first. The product roadmap includes security-sensitive capabilities such as:
- local encrypted vault;
- optional encrypted metadata or database storage;
- future GRID Private Cloud;
- possible multi-device access and sharing;
- future end-to-end encryption (E2EE), if separately approved.

These features have different security goals and must not be treated as one generic requirement called “encryption”.

Three distinct concerns must be separated:

1. **Local device/data-at-rest protection:** protecting application-owned data when a device or storage medium is powered off, locked, or physically accessed.
2. **GRID Vault / file encryption:** encrypting selected user files or copies under a user-controlled key, including streaming of large files.
3. **Cloud encryption and E2EE:** protecting data stored/transferred through GRID Private Cloud, with a separate decision about whether the service itself can decrypt customer content.

The product MVP does not include GRID Vault, client-side encrypted cloud storage, or E2EE. The MVP includes SHA-256 for integrity comparison and exact-duplicate candidate detection, but a cryptographic hash is not encryption and does not authenticate a file against an attacker.

A cryptographic design must account for key generation, storage, derivation, wrapping, rotation, recovery, backup, device portability, algorithm agility, and memory exposure. Choosing AES-256 or Argon2id alone does not create a secure system.

The design must also respect platform differences:
- Windows has user-scoped DPAPI and other platform cryptographic/key-management APIs.
- Android Keystore can keep key material non-exportable and may bind keys to secure hardware, depending on device support.
- Apple Keychain securely stores small secrets and cryptographic keys; Secure Enclave has specific key-type and hardware constraints and is not a general-purpose symmetric-key store.
- Linux desktop environments may expose Secret Service implementations such as GNOME Keyring or KWallet, but availability and unlock state cannot be assumed in every environment.

## 2. Decision drivers

1. Never implement cryptographic algorithms or protocols from scratch.
2. Use authenticated encryption with associated data (AEAD) for encrypted content.
3. Use cryptographically secure random key generation from vetted OS/library sources.
4. Separate keys by purpose and data scope.
5. Keep key material out of source control, logs, ordinary settings, and unprotected database fields.
6. Use OS-native protected key storage where available.
7. Define clear fallback behavior where a secure OS key store is unavailable.
8. Prevent nonce/IV reuse for algorithms that require uniqueness.
9. Support authenticated streaming for large files without loading the entire file into memory.
10. Make format and key metadata versioned for migration and recovery.
11. Make key loss and recovery limitations explicit to users.
12. Distinguish device encryption, application-level encryption, managed cloud encryption, and E2EE.
13. Avoid promising protection against a fully compromised or already-unlocked endpoint.
14. Keep MVP scope free of unneeded cryptographic dependencies and irreversible key-management commitments.

## 3. Options considered

### Option A — Implement cryptographic primitives and file-encryption format directly in GRID

**Advantages**
- Maximum control over internal format and dependencies.
- Can be tailored to GRID storage and streaming requirements.

**Disadvantages**
- High risk of design and implementation mistakes.
- Nonce management, authentication, key derivation, file framing, truncation detection, versioning, and recovery are easy to get wrong.
- Requires significant specialist review and long-term maintenance.
- Rust memory safety does not prove cryptographic protocol correctness.

**Assessment:** Rejected. GRID must use vetted cryptographic libraries and established constructions. GRID may define application-specific metadata and versioning around those constructions only after review.

### Option B — Use operating-system protection only for all future encryption needs

Examples include DPAPI, Android Keystore, Apple Keychain, and Linux Secret Service.

**Advantages**
- Uses platform-managed access controls and protected key storage.
- Can reduce direct exposure of key material.
- Fits platform-native application design.

**Disadvantages**
- APIs and portability differ.
- Some facilities protect a key or small secret but do not provide portable file encryption by themselves.
- User/account/machine binding can prevent cross-device recovery.
- Secure hardware support and algorithms vary by device.
- Linux Secret Service may be absent or locked.
- OS protection does not automatically provide a portable encrypted file format or E2EE.

**Assessment:** Selected as the default key-protection layer for local application secrets where available, but not as the only cryptographic layer.

### Option C — Use application-level AEAD with an explicit key hierarchy and platform-protected key wrapping

GRID generates random data keys, encrypts content with vetted AEAD constructions, and protects key-encryption/wrapping keys through platform-native secure storage or a separate user-controlled recovery mechanism.

**Advantages**
- Clear separation between content encryption and key storage.
- Can support large-file streaming and future encrypted backups.
- Can define an explicit portable encrypted format.
- Allows keys to be rotated or rewrapped independently from file content in suitable designs.
- Platform key stores can protect local unlock material.

**Disadvantages**
- Requires careful key hierarchy, recovery, versioning, and platform integration.
- An unwrapped data key may exist in application memory while an operation is active.
- Recovery across devices requires an explicit design and user experience.
- More than one crypto suite may be needed for different data/stream use cases.

**Assessment:** Selected as the recommended architecture for future Vault and encrypted objects, but not implemented in MVP.

### Option D — Require E2EE for all cloud storage from the first cloud release

**Advantages**
- The service can be designed not to receive plaintext content keys.
- Reduces the ability of cloud operators to decrypt customer file contents.
- Can improve confidentiality against some server-side compromise scenarios.

**Disadvantages**
- Key recovery, sharing, collaboration, indexing, preview, search, and multi-device enrollment become more complex.
- Server-side features may be unable to inspect content.
- Losing all user keys may make data permanently unrecoverable.
- Requires a distinct protocol, threat model, client trust model, and recovery design.
- It is not equivalent to ordinary encryption at rest.

**Assessment:** Not selected for the initial GRID Private Cloud baseline. E2EE remains a separate future decision requiring its own ADR and threat model.

## 4. Decision

GRID will follow a **layered cryptographic strategy**:

1. **MVP:** rely on OS/device data protection and app-private storage for local GRID metadata. Do not add a proprietary encrypted filesystem, Vault, or E2EE protocol to MVP.
2. **Local secret storage:** use the native OS secure storage facility for credentials and key-wrapping material when a future feature requires it.
3. **Future encrypted objects/Vault:** use vetted AEAD constructions with random data-encryption keys, a versioned envelope format, and explicit key-wrapping/recovery design.
4. **Password-based unlock:** use Argon2id as the preferred password-based key derivation function, with parameters selected by platform benchmark and stored alongside the KDF salt/algorithm version.
5. **Large-file encryption:** use a vetted authenticated streaming construction/library. Do not invent a custom chunk-encryption protocol.
6. **Cloud baseline:** use TLS in transit and managed encryption at rest with provider/KMS-managed keys as specified by the cloud security architecture. This is **not E2EE**.
7. **Future E2EE:** requires a separate approved ADR covering identity, device enrollment, key distribution, recovery, sharing, revocation, metadata leakage, and server threat model.

No algorithm or dependency is considered production-approved solely because it appears in this ADR as a candidate.

## 5. Security goals and non-goals

### 5.1 Goals

Depending on the feature and threat model, the design should protect against:
- offline access to copied application data when the OS/device remains locked and its platform protections remain effective;
- unauthorized access to locally stored key material by another ordinary OS user;
- modification or tampering of encrypted content, detected by AEAD authentication;
- truncation, reordering, removal, or modification of encrypted stream chunks when a streaming construction provides those guarantees;
- accidental key reuse across different cryptographic purposes;
- unauthorized server-side decryption in a future E2EE design, if that design is approved and correctly implemented.

### 5.2 Non-goals and limitations

Encryption does not by itself protect against:
- malware or an attacker controlling the endpoint while the user has unlocked the data;
- keyloggers, screen capture, malicious accessibility services, or compromised OS components;
- an attacker who can invoke an authorized application's key operations while the application/device is unlocked;
- plaintext copies made outside GRID;
- metadata deliberately left outside the encrypted container;
- weak passwords or compromised recovery material;
- loss of all keys and recovery methods;
- file deletion, physical destruction, or storage failure;
- every form of forensic recovery from SSDs, snapshots, journals, or backups.

Do not promise anti-forensic protection, universal secure deletion, or universal recovery.

## 6. MVP cryptographic boundary

### 6.1 What MVP does

- Use SHA-256 for selected hashing and exact-duplicate candidate identification.
- Use OS-private application directories and normal OS access controls for the local database and app state.
- Respect OS full-disk/device encryption where the user has enabled it.
- Keep secrets out of logs and source control.
- Use TLS for any future network connection when such a connection is introduced and approved.
- Maintain a dependency and security review process.

### 6.2 What MVP does not do

- No GRID Vault.
- No automatic encryption of arbitrary user files.
- No proprietary encrypted filesystem/container.
- No application-level encryption of the entire SQLite database unless a new requirement and ADR approve it.
- No E2EE cloud synchronization.
- No password-based local master-key scheme.
- No custom cryptographic protocol.
- No cloud KMS dependency for local-only functions.

### 6.3 Local SQLite protection

Under ADR-0004, the default MVP SQLite database is stored in a private application data directory. Standard SQLite database files are not automatically encrypted by the SQLite library.

Therefore:
- GRID must not describe the local database as application-encrypted in MVP.
- Device full-disk encryption and OS account/sandbox permissions are the baseline protection.
- The database may contain sensitive metadata such as file names, references, tags, and workspace names; this residual exposure must be documented.
- If application-level database encryption becomes mandatory, evaluate a supported encrypted SQLite implementation, including WAL/journal behavior, backup compatibility, migration, key lifecycle, platform build, and licensing. SQLite SEE, for example, is a separately licensed SQLite extension; it is not part of the ordinary public-domain SQLite library.
- A database encryption choice must be made before shipping sensitive metadata under a promise of application-level encryption.

This ADR does not authorize the team to claim that OS full-disk encryption is always enabled or hardware-backed. The product may describe the OS-level dependency and expose the relevant platform limitation.

## 7. Cryptographic primitives and algorithm policy

### 7.1 Authenticated encryption

Future GRID encrypted objects must use an AEAD construction. AEAD provides confidentiality and integrity/authenticity for the ciphertext and can authenticate associated metadata without encrypting that metadata.

Candidate suites:

| Suite | Candidate use | Important constraints | Status |
|---|---|---|---|
| AES-256-GCM with 128-bit tag | Small records, wrapped keys, or object encryption where nonce management is robust | 96-bit nonce is the common profile; nonce uniqueness per key is critical | Candidate |
| XChaCha20-Poly1305 | Cross-platform AEAD where software portability and extended nonce are useful | Use a vetted implementation; do not invent nonce or framing behavior | Candidate |
| libsodium `crypto_secretstream_xchacha20poly1305` | Large-file streaming/chunked encryption | Uses a framed stream with authenticated chunks, final marker, and rekey support | Candidate for Vault PoC |

No unauthenticated encryption mode such as raw CBC/CTR without a reviewed authentication construction is permitted for new GRID encrypted objects.

### 7.2 Nonce/IV policy

- A nonce/IV need not be secret, but it must follow the selected algorithm's requirements.
- For AES-GCM, nonce reuse with the same key is a severe security failure. The system must guarantee nonce uniqueness under each key and persist the state safely.
- Random nonce generation is not a substitute for analyzing collision probability and per-key invocation limits.
- If a counter/sequence design is used, it must be crash-safe, concurrency-safe, and resistant to rollback.
- For XChaCha20-Poly1305, the extended nonce reduces accidental collision risk when used correctly, but the application must still follow the library's nonce generation and usage limits.
- Stream protocols must use their documented nonce/state management and finalization behavior.
- Do not reuse a nonce after a failed or interrupted operation if the protocol's state may have advanced.

The PoC must validate the selected library's nonce requirements and failure/restart behavior before an algorithm suite is accepted.

### 7.3 Authentication tags

- Use full-strength authentication tags recommended by the selected construction.
- Do not truncate tags to save a few bytes without a separate cryptographic review.
- Decryption must fail closed on an invalid tag.
- Never expose unauthenticated plaintext as a successfully verified file.
- Streaming decryption must not report success until final stream authentication/completion has been verified.

### 7.4 Hashing

SHA-256 in MVP is used for content comparison and integrity diagnostics.

It is not:
- encryption;
- password hashing;
- a digital signature;
- proof of file origin;
- proof that the file is safe;
- proof that two paths refer to one physical storage object.

Do not use SHA-256 alone to store or verify user passwords. Do not describe a duplicate hash as a security authenticity check.

## 8. Password-based key derivation

### 8.1 Decision

If a future feature uses a user password/passphrase to unlock or wrap a random key, the preferred KDF is **Argon2id** as specified by RFC 9106, implemented through a vetted maintained library.

The password must not be used directly as an AES/ChaCha encryption key.

### 8.2 Salt and parameter storage

- Generate a unique random salt for each independently protected key hierarchy.
- A 16-byte salt is the RFC 9106 recommended password-hashing salt length.
- Store algorithm identifier, version, salt, memory cost, iteration/pass count, and parallelism alongside the protected key metadata.
- Store the derived/wrapped-key format version.
- Verify and bound parameters before running the KDF, so a tampered metadata record cannot request unbounded memory or CPU.
- Support future parameter upgrades by rewrapping keys after successful unlock.

### 8.3 Parameter selection

RFC 9106 includes a high-memory first recommendation and a lower-memory recommendation for constrained environments. The lower-memory profile specified in the RFC uses Argon2id with 64 MiB, three passes, and four lanes. This is a useful starting point for device testing, not a universal hard-coded GRID value.

The team must benchmark:
- lowest supported Android hardware;
- representative Android hardware;
- minimum supported desktop hardware;
- concurrent unlock attempts;
- available memory under pressure;
- acceptable user-perceived unlock latency.

Choose parameters that meet the security objective without causing avoidable app termination or denial of service on supported devices. Do not silently lower parameters on low-end devices without storing the selected parameters and documenting the security trade-off.

### 8.4 Password handling

- Keep plaintext passwords in memory only as long as required.
- Avoid logging passwords or derived keys.
- Use memory-clearing facilities provided by vetted libraries where available, while recognizing that high-level language/runtime copies and OS behavior may prevent a complete wipe guarantee.
- Apply attempt throttling and platform-appropriate authentication policy.
- Do not use a password KDF as a substitute for account authentication or authorization.

## 9. Key hierarchy and lifecycle

### 9.1 Envelope-encryption model

Future encrypted GRID objects should use envelope encryption:

```text
OS Secure Storage / User Recovery Mechanism
                    |
                    v
      Key Encryption Key (KEK)
                    |
          wraps / unwraps
                    |
                    v
        Random Data Encryption Key
                    |
           encrypts / decrypts
                    |
                    v
        Encrypted file or object
```

A more complete implementation may include:
- profile root key;
- feature-specific wrapping keys derived with a key-separation KDF;
- per-file or per-object data encryption keys (DEKs);
- separate recovery wrapping key;
- key version and algorithm suite identifier.

Exact hierarchy depends on the feature and must be reviewed in its own design.

### 9.2 Key generation

- Generate root keys, wrapping keys, and DEKs using an approved cryptographically secure random source.
- Do not derive every file's DEK by reusing one raw password-derived key.
- Prefer random per-object DEKs for independently encrypted objects.
- Use a key derivation function such as HKDF with explicit context labels when deriving purpose-specific keys from a high-entropy root key.
- Never reuse one key for encryption, authentication, signing, and unrelated purposes.

### 9.3 Key wrapping and rewrapping

- Protect random root/DEK material using a platform-protected KEK or an explicitly designed user recovery mechanism.
- Rewrapping a DEK under a new KEK may permit rotation without re-encrypting the entire file, where the format supports it.
- Compromise of a DEK generally requires re-encrypting the affected content under a new DEK.
- Algorithm migration may require full decrypt-and-reencrypt with a new versioned format.
- Never overwrite the only valid wrapped-key record before the new record has been verified and safely committed.

### 9.4 Key versioning

Every encrypted object/container must identify:
- format version;
- algorithm suite ID;
- key ID/version;
- KDF identifier/version if used;
- salt and KDF parameters if used;
- nonce/header required by the suite;
- authenticated metadata needed for decryption;
- chunk/framing information where applicable.

Never infer encryption parameters from a filename or file extension.

### 9.5 Key rotation

Future Vault and cloud designs must define:
- routine rotation policy;
- compromise-triggered rotation;
- DEK rewrapping;
- DEK replacement and content re-encryption;
- key revocation and device removal;
- migration from old algorithm suites;
- backup compatibility during rotation.

Rotation must be transactional or recoverable. The application must retain a valid decryption path until the new key/version has been verified.

## 10. Platform key storage strategy

The native application owns OS-specific secret/key store integration. The Rust Shared Core must consume a narrow key-provider interface rather than directly importing all OS keychain frameworks.

| Platform | Preferred local protection facility | Design notes and limitations |
|---|---|---|
| Windows | DPAPI, user-scoped by default; evaluate CNG/other APIs for specific needs | `CryptProtectData` normally binds protected data to the same user and computer. Do not use machine-wide scope for user secrets by default. Password reset/recovery and profile migration limitations must be documented. |
| Linux | Secret Service through libsecret; KWallet/desktop integration where available | Availability and unlocked state vary by desktop/session. Do not silently fall back to plaintext files if Secret Service is unavailable. Offer a reviewed passphrase-based path or disable the dependent feature. |
| Android | Android Keystore | Prefer non-exportable keys and query whether hardware security level is available. Hardware backing is device-dependent and must not be promised universally. |
| macOS | Keychain Services | Store small secrets and keys in Keychain with appropriate access controls. Secure Enclave is an optional facility for supported asymmetric key operations, not a universal symmetric-key vault. |

### 10.1 Key-provider interface

The platform adapter should expose a narrow capability-oriented contract such as:

```text
KeyProvider
  generate_wrapping_key()
  protect_key_material(key_id, bytes)
  unprotect_key_material(key_id, protected_blob)
  delete_key(key_id)
  query_key_capabilities()
  require_user_presence_if_supported()
```

This is illustrative. The final interface must account for platform keys that are non-exportable and can only perform operations in the OS service. Do not assume every provider can return raw key bytes to Rust.

### 10.2 Linux fallback policy

If no usable OS secret service is available:
- do not write raw keys to JSON, SQLite, environment variables, or a plaintext config file;
- a future feature may offer an explicit passphrase-based unlock flow with Argon2id;
- if no supported secure mode is available, the feature must be unavailable with a clear explanation.

Do not create an insecure fallback simply to make every Linux desktop behave identically.

### 10.3 Hardware-backed claims

- Query platform capabilities at runtime.
- Record whether a key is software-backed or hardware-backed where the OS exposes that distinction.
- Do not imply that a key is hardware-backed merely because it is stored in Android Keystore or Apple Keychain.
- Do not promise StrongBox, Secure Enclave, TPM, or equivalent hardware on every supported device.
- A compromised unlocked endpoint may still be able to ask the OS to use an authorized key even if the key material is non-exportable.

## 11. GRID Vault future design constraints

GRID Vault is not part of MVP. When approved, it must follow these constraints:

1. Vault encryption must be explicit; users choose which files/copies are placed in the Vault.
2. A Vault file/container must have a documented, versioned, authenticated format.
3. Large files must use a vetted streaming AEAD construction, not ad hoc independent chunk encryption.
4. Each chunk must be bound to its sequence/context so that truncation, reordering, duplication, or substitution is detected.
5. A final authenticated marker or equivalent completion proof must be required before reporting successful decryption.
6. File metadata that could reveal sensitive names or structure must be included in the Vault threat model; encrypting content alone may leave metadata exposed.
7. The original source must not be deleted automatically after encryption.
8. “Move into Vault” must be a separate workflow with verification, user confirmation, and explicit source-retention policy.
9. Decryption/export must use a safe staging destination and atomic commit where supported.
10. Lost-key behavior and recovery must be explained before a user stores important data in Vault.
11. Vault locking, idle timeout, device authentication, clipboard, preview cache, thumbnails, and crash recovery require explicit design.
12. Vault must not claim to protect plaintext while the user is actively viewing or editing it on a compromised endpoint.

### 11.1 Streaming library candidate

The libsodium `crypto_secretstream_xchacha20poly1305` API is a candidate for the Vault streaming PoC. Its documented properties include authenticated messages, detection of truncation/removal/reordering/modification, a final tag, and rekey support. This makes it relevant to large-file streams, but does not automatically approve libsodium as a production dependency. Build support, FFI/native packaging, versioning, license, and security maintenance must be evaluated.

A Rust-native implementation may also be evaluated if it provides an equivalent established framing protocol. Do not write a custom chunk protocol merely to avoid a dependency.

## 12. GRID Private Cloud, managed encryption, and E2EE

These terms must remain distinct in product documentation.

### 12.1 Transport encryption

Any future network connection must use authenticated TLS with current platform/library defaults and proper certificate validation. Never disable certificate validation to work around development issues in production code.

### 12.2 Managed encryption at rest

The initial GRID Private Cloud architecture may use:
- TLS for data in transit;
- server-side encryption at rest for databases, object storage, backups, and relevant volumes;
- cloud/KMS-managed keys or an approved envelope-encryption design;
- strict tenant isolation and least-privilege service access;
- audited administrative access and key operations.

In this model, the service may technically access plaintext during authorized server-side processing. Therefore it is **not E2EE** and must not be marketed as such.

### 12.3 E2EE is a separate product/security decision

If E2EE is introduced, it requires a separate ADR and threat model that covers:
- client identity and device enrollment;
- key generation and distribution;
- device-to-device trust;
- account recovery and lost-device recovery;
- sharing and collaboration;
- revocation and removed devices;
- multi-user/organization key management;
- encrypted metadata and search limitations;
- server-side preview, indexing, malware scanning, and deduplication limitations;
- backup and restore;
- forward secrecy or its absence;
- compromise and recovery procedures.

An E2EE server must not possess a key or recovery path that silently allows it to decrypt user content while continuing to claim that the service cannot decrypt it.

### 12.4 Tenant isolation remains mandatory

Encryption does not replace authorization. Even if data is encrypted at rest, GRID Private Cloud must enforce tenant isolation at the application, storage, metadata, cache, worker, backup, restore, and sharing layers as defined by the Security Architecture.

## 13. Backup, recovery, and portability

Cryptography can make data unrecoverable if keys are lost. This must be treated as a product requirement, not an implementation detail.

Before any Vault or encrypted-backup release:
- define whether keys are device-bound, user-portable, or organization-managed;
- define whether a recovery key exists;
- define who controls recovery material;
- define what happens when a device is lost, reset, or replaced;
- test recovery from a clean installation;
- test recovery when the OS key store is unavailable;
- test backup while keys are being rotated;
- clearly explain that loss of all valid keys/recovery material may mean permanent loss of encrypted content.

Recovery options must be explicit and opt-in. A recovery mechanism that lets GRID support staff decrypt a user's Vault must not be described as zero-knowledge or E2EE.

For a future E2EE service, recovery keys should be controlled by the user or an explicitly defined organization policy. A server-side password reset must not silently imply cryptographic recovery.

## 14. Secure memory, logs, and diagnostics

- Keep plaintext keys and passwords in memory for the shortest practical time.
- Use vetted zeroization support where available.
- Recognize that copies may exist in registers, stack frames, runtime buffers, swap, crash dumps, or OS-managed memory; do not promise perfect wiping.
- Do not log keys, passwords, recovery phrases, ciphertext-plus-key combinations, plaintext file contents, or secret-service payloads.
- Redact sensitive provider paths and Vault filenames from diagnostics unless the user explicitly chooses a diagnostic export with disclosure.
- Disable or protect crash dumps for processes handling sensitive key material according to platform policy.
- Clipboard handling and preview caches require separate treatment if Vault content is displayed.
- Never include secret material in telemetry or analytics.

## 15. Consequences

### 15.1 Positive consequences

- MVP avoids premature crypto complexity and irreversible key-format decisions.
- Future Vault and encrypted objects have a clear key hierarchy and AEAD direction.
- Platform-native secure storage is used according to its actual capabilities.
- Cloud encryption at rest is not confused with E2EE.
- Password-derived keys are separated from content encryption keys.
- Large-file encryption must use authenticated streaming rather than unsafe ad hoc chunking.
- Key loss, recovery, and portability are treated as explicit user-facing concerns.

### 15.2 Negative consequences and trade-offs

- Local metadata is not application-encrypted in MVP; it relies on OS account/private storage and device encryption.
- A future Vault requires substantial UX, testing, recovery, and security review.
- Platform key stores are not equivalent and may have different recovery/portability behavior.
- Argon2id parameters must be benchmarked across low-end devices.
- E2EE will constrain some cloud-side features and add device/key management complexity.
- Encrypted backups without recovery planning can create permanent data loss.

These trade-offs are accepted provisionally, given the current MVP scope.

## 16. Validation plan

### 16.1 MVP validation

- Confirm database and local metadata are stored in platform-private locations.
- Confirm no secrets are stored in plaintext settings or logs.
- Confirm app packaging respects OS sandbox and account boundaries.
- Confirm SHA-256 is used only for its documented purposes.
- Confirm no unapproved cryptographic library is introduced.

### 16.2 Future local key-store PoC

When a feature requires local key storage, validate:
- Windows user-scoped DPAPI behavior and recovery limitations;
- Linux Secret Service availability, locked state, and fallback behavior;
- Android Keystore key generation, access policy, and hardware security level reporting;
- macOS Keychain storage/access controls and Secure Enclave limitations where used;
- application restart and OS account changes;
- key deletion and feature reset behavior;
- no plaintext key logging or persistence.

### 16.3 Future Vault PoC

Before Vault can be accepted:
- independently review threat model and key hierarchy;
- benchmark Argon2id on all minimum supported device classes;
- validate authenticated encryption/decryption on small and large files;
- test truncation, reordering, bit flips, wrong key, wrong header, and tampered metadata;
- test interrupted encryption/decryption and cleanup;
- test rekey and recovery;
- test backup/restore and fresh-device recovery;
- perform fuzzing and independent cryptographic/security review;
- verify library licensing and supply-chain status.

### 16.4 Acceptance criteria

This ADR may move to `Accepted` when:
- MVP crypto boundaries are reflected in code and product messaging;
- no unsupported encryption/E2EE claim exists;
- key storage responsibilities are mapped to native platform adapters;
- algorithm selection and cryptographic libraries remain gated behind feature-specific PoC/review;
- local database protection limitations are documented;
- the Product Owner and Security/Technical reviewers approve the strategy.

A later Vault or E2EE feature requires its own accepted design before implementation or public claims.

## 17. Implementation rules for coding agents

While this ADR is `Proposed`:

- Do not implement GRID Vault or E2EE in MVP.
- Do not add cryptography because a task says “encrypt securely” without an approved design.
- Do not implement primitives, KDFs, nonce generation protocols, or file-encryption framing from scratch.
- Do not use passwords directly as encryption keys.
- Do not use SHA-256 as a password hash or authentication mechanism.
- Do not reuse an AES-GCM nonce under the same key.
- Do not store raw keys in SQLite, JSON, environment variables, or logs.
- Do not assume Android Keystore/Apple Keychain means every key is hardware-backed.
- Do not assume Linux Secret Service exists or is unlocked.
- Do not silently downgrade to plaintext key storage.
- Do not call managed encryption at rest “E2EE”.
- Do not claim secure erase, anti-forensics, universal recovery, or zero-knowledge without evidence.
- Do not mark this ADR `Accepted` automatically.

After acceptance:
- implement platform key providers behind a narrow interface;
- use versioned algorithm suites and key identifiers;
- use authenticated encryption for future encrypted objects;
- add negative cryptographic tests and recovery tests;
- obtain security review before changing cipher/KDF/format versions.

## 18. Revisit conditions

Revisit this ADR if:
- GRID Vault becomes an approved MVP/P1 commitment;
- application-level local database encryption becomes mandatory;
- GRID Private Cloud requires E2EE;
- compliance or customer requirements specify an approved cryptographic module or algorithm;
- platform key-storage capabilities materially change;
- a selected primitive/library receives a relevant vulnerability or is no longer maintained;
- device portability or organization-managed recovery becomes a committed requirement.

Changes must be recorded in a new ADR that supersedes this one. Do not silently rewrite historical decisions or existing encrypted formats.

## 19. References

- RFC 9106 — Argon2 Memory-Hard Function: https://www.rfc-editor.org/rfc/rfc9106.html
- NIST SP 800-38D — GCM and GMAC: https://csrc.nist.gov/pubs/sp/800/38/d/final
- NIST IR 8459 — Block Cipher Modes of Operation: https://nvlpubs.nist.gov/nistpubs/ir/2024/NIST.IR.8459.pdf
- Android Developers — Android Keystore system: https://developer.android.com/privacy-and-security/keystore
- Apple Developer Documentation — Keychain Services: https://developer.apple.com/documentation/security/keychain-services
- Apple Developer Documentation — Protecting keys with the Secure Enclave: https://developer.apple.com/documentation/security/protecting-keys-with-the-secure-enclave
- Microsoft Learn — `CryptProtectData` and DPAPI: https://learn.microsoft.com/en-us/windows/win32/api/dpapi/nf-dpapi-cryptprotectdata
- GNOME libsecret — Secret Service API: https://gnome.pages.gitlab.gnome.org/libsecret/libsecret-simple-api.html
- libsodium — Encrypted streams and file encryption: https://doc.libsodium.org/secret-key_cryptography/secretstream
- libsodium — Password hashing and key derivation: https://doc.libsodium.org/password_hashing/default_phf
- SQLite — Encryption Extension (SEE): https://www.sqlite.org/com/see.html
- RustCrypto — AES-GCM: https://docs.rs/aes-gcm/latest/aes_gcm/
- RustCrypto — ChaCha20-Poly1305 / XChaCha20-Poly1305: https://docs.rs/chacha20poly1305/latest/chacha20poly1305/
- ADR-0002: Rust Shared Core.
- ADR-0003: FFI Integration.
- ADR-0004: Local Database.
- ADR-0005: File Provider Abstraction.
- ADR-0007: Preview Engine.
- `MVP-Scope.md`.
- `Security-Architecture.md`.
- `database-design.md`.
- `Platform-Support-Matrix.md`.
- `AGENTS.md`.

---

## Approval

| Role | Name | Decision | Date |
|---|---|---|---|
| Product Owner | TBD | Pending | TBD |
| Technical Lead | TBD | Pending | TBD |
| Security / Cryptography Reviewer | TBD | Pending | TBD |
| Rust/Core Engineering Review | TBD | Pending | TBD |
| Windows Engineering Review | TBD | Pending | TBD |
| Linux Engineering Review | TBD | Pending | TBD |
| Android Engineering Review | TBD | Pending | TBD |
| macOS Engineering Review | TBD | Pending | TBD |
