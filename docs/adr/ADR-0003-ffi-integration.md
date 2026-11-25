# ADR-0003: FFI Integration

| Field | Value |
|---|---|
| ADR ID | ADR-0003 |
| Title | FFI Integration |
| Product | GRID File Manager |
| Status | Proposed |
| Date | 2026-11-14 |
| Decision owners | Product Owner and Technical Lead |
| Related ADRs | ADR-0001 Native Platform Strategy; ADR-0002 Rust Shared Core; ADR-0005 File Provider Abstraction |
| Related documents | MVP-Scope.md; SRS.md; Technical Architecture; Security Architecture; Platform-Support-Matrix.md; AGENTS.md |

> **Status note:** This ADR establishes a recommended integration contract for the PoC. It becomes an accepted decision only after working integrations are tested on the target platforms. No coding agent may mark this ADR `Accepted` based only on a successful compile.

---

## 1. Context

GRID File Manager uses native applications for Windows, Linux, Android, and macOS while sharing selected domain logic in Rust.

The Rust Shared Core must therefore communicate with host applications written in different languages:

- Windows: C# / WinUI 3;
- Linux: Rust / GTK4 / Libadwaita;
- Android: Kotlin / Jetpack Compose;
- macOS: SwiftUI / AppKit.

A cross-language boundary introduces risks that do not exist in ordinary Rust-to-Rust calls:
- incompatible calling conventions or data layouts;
- unclear ownership and lifetime of memory;
- use-after-free, double-free, or memory leaks;
- invalid pointers, lengths, string encodings, or enum values;
- thread-affinity violations and unsafe callbacks;
- panic or exception propagation across runtimes;
- cancellation and progress behavior that differs between the host and core;
- incompatible native library versions or packaging;
- excessive call overhead when passing large amounts of data.

The integration design must be narrow, stable, testable, and explicit about ownership. It must not expose Rust implementation details as a public contract.

## 2. Decision drivers

1. Memory safety and deterministic ownership across language boundaries.
2. Stable ABI and compatibility across supported platforms and CPU architectures.
3. Clear, documented error semantics.
4. No Rust panic or foreign exception crossing an unsupported ABI boundary.
5. Minimal cross-language callback and threading complexity.
6. Low overhead for common domain operations and streaming data.
7. Compatibility with native application lifecycle and permission models.
8. Ability to validate the boundary using small, independent PoCs.
9. Ease of debugging, packaging, and release testing.
10. Avoidance of an unnecessary abstraction framework before the requirements are proven.

## 3. Options considered

### Option A — Expose Rust's native Rust ABI to all host languages

**Advantages**
- Direct access to Rust types and functions for Rust consumers.
- Less work for Rust-to-Rust modules.

**Disadvantages**
- Rust's native ABI is not a stable public interface for unrelated language runtimes.
- C#, Kotlin, and Swift cannot safely consume arbitrary Rust types.
- Rust ownership and type layout are not suitable as an unmanaged public contract.
- Compiler and crate changes can break consumers.

**Assessment:** Rejected for non-Rust host applications. Direct Rust calls remain appropriate inside the Linux application and Rust workspace when crate boundaries and compiler versions are controlled.

### Option B — Stable C ABI facade for every non-Rust host

A narrow C-compatible interface is exposed by Rust. Windows, macOS, and Android host applications use language-specific interop to consume it.

**Advantages**
- C ABI is broadly supported by native toolchains and language interop systems.
- The interface can use opaque handles and fixed-layout data structures.
- Rust implementation details remain hidden.
- A C header can serve as a language-neutral contract.

**Disadvantages**
- The team must design ownership, error, string, and buffer conventions explicitly.
- Android still needs a JNI bridge between Kotlin and the native library.
- C ABI does not automatically make pointer usage safe.
- Header and binary compatibility must be tested.

**Assessment:** Selected as the base contract for Windows and macOS. Android will use a thin JNI-facing layer with equivalent domain semantics.

### Option C — Use a higher-level binding generator across all non-Rust hosts

Examples include UniFFI or a custom binding-generation system.

**Advantages**
- Can reduce repetitive bindings for supported languages.
- Can generate type mappings and wrapper code.
- May simplify some ownership and serialization patterns.

**Disadvantages**
- Language and platform support must be checked against the exact versions and target toolchains.
- Generated code can obscure low-level lifetime and threading behavior.
- It introduces generator/runtime dependencies and generated-artifact workflows.
- It may not fit every application boundary equally well, particularly JNI and platform-specific data access.
- It does not eliminate the need for clear operation, permission, and lifecycle design.

**Assessment:** Not selected as a mandatory baseline. It may be evaluated in a separate PoC if it materially reduces maintenance without weakening control over the public contract.

### Option D — Use a local IPC/service process

The Rust core runs as a separate process and communicates with native applications through IPC.

**Advantages**
- Strong process boundary and independent crash containment.
- No in-process FFI ownership crossing.
- Potentially reusable by multiple local clients.

**Disadvantages**
- Adds process lifecycle, IPC protocol, permissions, startup, packaging, and deployment complexity.
- Requires serialization and transport for local operations.
- Android and sandboxed environments make a persistent helper process more complicated.
- Adds latency and operational failure modes to a local-first file manager.
- Not justified for the current MVP.

**Assessment:** Rejected for the initial local Shared Core. Reconsider only if future isolation or multi-process requirements justify it.

## 4. Decision

GRID File Manager will use a **narrow, versioned native interface** for non-Rust clients.

The integration direction is:

| Platform | Host | Integration path | Decision |
|---|---|---|---|
| Windows | C# / WinUI 3 | Rust library exposing C ABI, consumed through .NET P/Invoke; prefer source-generated `LibraryImport` when supported by the selected .NET baseline | Recommended |
| Linux | Rust / GTK4 / Libadwaita | Direct Rust crate dependency or direct Rust calls within the application workspace | Recommended |
| Android | Kotlin / Jetpack Compose | JNI entry points backed by Rust; Kotlin owns Android APIs and lifecycle | Recommended |
| macOS | SwiftUI / AppKit | Rust library exposing C ABI and a C header imported by Swift | Recommended |

The C ABI is the contract style, not a promise that every platform must use the same wrapper source code. Android's JNI layer is a platform-specific binding surface and must map to equivalent domain operations.

### 4.1 Integration principles

1. Expose only functions that host applications need.
2. Keep all Rust-native types behind the Rust boundary.
3. Use opaque handles for Rust-owned state.
4. Use fixed-width integer types and explicitly versioned C-compatible structures.
5. Make memory ownership explicit for every pointer and buffer.
6. Use UTF-8 byte buffers with explicit lengths for cross-language text.
7. Return stable status codes; do not use exceptions as the FFI error contract.
8. Never allow Rust panics or foreign exceptions to cross an unsupported ABI boundary.
9. Avoid callbacks from Rust into host languages in the first PoC.
10. Avoid holding host-owned pointers or JNI references after a call returns.
11. Keep calls coarse-grained; do not cross the boundary for every byte or UI row.
12. Keep OS access, permission prompts, and app lifecycle in the native host.

## 5. Public ABI design

### 5.1 Export surface

The public FFI facade should expose a small set of versioned C functions. Function names should use a stable prefix, for example `grid_ffi_` or `grid_core_`.

Illustrative API shape:

```c
typedef struct GridCoreHandle GridCoreHandle;
typedef struct GridHashHandle GridHashHandle;

typedef uint32_t GridStatus;

GridStatus grid_ffi_get_abi_version(uint32_t* out_version);
GridStatus grid_core_create(GridCoreHandle** out_handle);
void       grid_core_destroy(GridCoreHandle* handle);

GridStatus grid_hash_create(GridHashHandle** out_handle);
GridStatus grid_hash_update(
    GridHashHandle* handle,
    const uint8_t* data,
    size_t data_len
);
GridStatus grid_hash_finish(
    GridHashHandle* handle,
    uint8_t* out_digest,
    size_t out_digest_capacity,
    size_t* out_digest_len
);
void       grid_hash_destroy(GridHashHandle* handle);
```

This is an illustrative contract, not a finalized header or a requirement to implement exactly these symbol names. The PoC must validate the calling convention, buffer behavior, error model, and host-language ergonomics before the header is frozen.

### 5.2 Data types

Permitted public types should be limited to:
- fixed-width integers (`uint8_t`, `uint32_t`, `uint64_t`, signed equivalents);
- `size_t` only where its platform-width semantics are explicitly documented and consistently mapped;
- pointers to opaque handles;
- pointers to byte buffers with explicit lengths;
- simple `#[repr(C)]` structures with documented layout and versioning.

Avoid exposing:
- Rust `String`, `str`, `Vec`, `PathBuf`, `OsString`, `Option`, `Result`, trait objects, references, or Rust enums directly;
- C++ classes or exceptions;
- host-language objects or callbacks whose lifetime cannot be controlled;
- raw Rust allocator-owned pointers without a matching library-owned destructor.

For C-facing enums, use documented integer constants or a fixed-width integer field. The host must handle unknown future values safely.

### 5.3 Structure versioning

Any public structure that may evolve should include a version or `struct_size` field. The contract must define:
- which fields are mandatory;
- whether unknown trailing fields are ignored;
- how older callers interact with newer libraries;
- how newer callers detect an older library;
- which changes require an ABI major version increment.

Do not rely on compiler-specific enum layout, implicit packing, or undocumented padding.

### 5.4 String and path representation

Cross-language text must use UTF-8 with explicit byte length, unless a platform-specific native API requires a different representation at the adapter boundary.

Rules:
- Do not assume every string is NUL-terminated.
- Do not truncate at embedded NUL without validation and an explicit error.
- Validate UTF-8 before interpreting input as text.
- Set documented maximum input sizes.
- Do not assume a path string is a universal file identity.
- Preserve URI/provider identity and permission scope in the provider-aware contract.
- Never normalize or rewrite a user's path in a way that changes the target object silently.

The native platform adapter remains responsible for translating native path/URI types into a validated provider-aware request.

## 6. Memory ownership and lifetime

Memory ownership must be documented for every public function.

### 6.1 Default ownership rules

1. Host-owned input buffers remain owned by the host.
2. Rust may read an input buffer only for the duration of the documented call unless an explicit copy/ownership transfer is part of the contract.
3. Rust must not retain a pointer to host memory after the call returns unless a separate pinned/retained-handle contract has been designed and reviewed.
4. Rust-owned state is exposed as an opaque handle.
5. An opaque handle is destroyed only by its matching Rust-exported destroy function.
6. A handle must not be freed by the host language's allocator.
7. A handle must not be used after destruction.
8. Null, invalid, stale, and already-destroyed handles must be handled according to a documented defensive policy; invalid arbitrary pointers cannot always be safely dereferenced, so callers must obey the contract.
9. Returned buffers must have one explicit ownership policy and one matching release function if allocation is required.
10. Never mix allocators by allocating in Rust and freeing with `free`, `delete`, .NET GC, Kotlin GC, or Swift ARC.

### 6.2 Preferred buffer policy

Prefer caller-provided output buffers when the expected size is known and bounded. The function should return the required length when the buffer is too small, without writing past the supplied capacity.

For variable-sized results, choose one of:
- a two-call size-query then fill pattern; or
- an opaque result/buffer handle with a Rust-exported release function.

Do not return a Rust `Vec` or `String` layout to a host application.

### 6.3 Handle lifecycle

Every handle type must document:
- creation function;
- destruction function;
- whether it is thread-confined;
- whether concurrent access is allowed;
- whether operations can fail after creation;
- whether destroy is idempotent or must be called exactly once;
- what happens to unfinished work when it is destroyed.

The default PoC policy is that each stateful handle is owned by one host-side operation context and is not accessed concurrently. Separate handles may be used concurrently if the implementation and tests establish that this is safe.

## 7. Error model

The FFI boundary must use stable status codes. It must not expose Rust error types or panic messages as a public ABI.

Suggested status categories:

| Code category | Meaning |
|---|---|
| `OK` | Operation completed successfully |
| `INVALID_ARGUMENT` | Input value, pointer, length, or structure is invalid |
| `INVALID_HANDLE` | Handle is null, stale, or not valid for the operation |
| `BUFFER_TOO_SMALL` | Output capacity is insufficient; required size may be returned |
| `UNSUPPORTED` | Operation or requested capability is not supported |
| `PERMISSION_DENIED` | Host/provider reports that access is not authorized |
| `NOT_FOUND` | Referenced object is unavailable or no longer exists |
| `CONFLICT` | Destination or operation conflict |
| `CANCELLED` | Operation was cancelled before completion |
| `RESOURCE_EXHAUSTED` | Memory, disk, or another required resource is unavailable |
| `IO_ERROR` | Underlying input/output operation failed |
| `INTERNAL_ERROR` | Unexpected internal failure |
| `INTERNAL_PANIC` | A Rust panic was caught inside the FFI wrapper, where the build's panic strategy permits recovery |

Exact numeric values and the complete error taxonomy must be defined in the public header and shared contract tests before implementation leaves PoC.

### 7.1 Error details

If detailed diagnostics are required, provide a separate bounded error-detail API or structured output buffer.

Error details must:
- be safe to expose to the host;
- avoid file contents, credentials, encryption keys, tokens, and unnecessary personal paths;
- distinguish stable error code from diagnostic text;
- be valid only for a documented lifetime;
- not rely on reading a global mutable "last error" value from concurrent calls.

Prefer per-call result details over process-global error state.

### 7.2 Host-language mapping

- C# maps status codes into typed application results/exceptions at the managed boundary; expected operational failures should generally remain result states, not crash the UI.
- Kotlin maps JNI results into typed Kotlin results or domain errors; coroutine cancellation must be coordinated explicitly with native operation cancellation.
- Swift maps status codes into typed Swift errors/results; native errors must not bypass Swift concurrency or UI-thread rules.
- Linux Rust callers use native Rust `Result` internally and should not need to pass through the C ABI unless a specific module requires it.

## 8. Panic and exception containment

No Rust panic or foreign-language exception may cross the public boundary unless a future ABI-specific design explicitly permits it and is reviewed. The initial design does not permit cross-boundary unwinding.

Requirements:
- Public FFI functions validate inputs before use.
- Fallible work returns structured status codes.
- FFI wrapper functions contain Rust panics internally where unwinding is enabled and translatable.
- A panic must never unwind into C#, Kotlin/JNI, or Swift as though it were a supported error mechanism.
- Foreign exceptions must not cross into Rust through callbacks.
- Do not rely on panic catching as a substitute for correct error handling.
- The build panic strategy must be documented and tested for each release target.

If the build uses `panic=abort`, a panic terminates the process and cannot be translated into an error result. Therefore, the PoC must explicitly decide whether supported builds use unwind containment or accept process termination on panic. Do not claim `INTERNAL_PANIC` recovery for an aborting build.

A panic hook must not log sensitive inputs or file contents.

## 9. Threading, async work, progress, and cancellation

### 9.1 Initial boundary policy

The first PoC will avoid Rust-to-host callbacks and will not expose a Rust async runtime object across FFI.

The native host owns:
- UI thread dispatch;
- operation scheduling;
- app lifecycle;
- background task policy;
- user-visible progress presentation;
- Android coroutine/WorkManager or foreground execution decisions;
- cancellation initiated by the user or lifecycle.

The Rust facade provides short, well-defined calls and stateful operation contexts where required.

### 9.2 Chunk-fed streaming operation

For the first cross-language streaming proof, use a chunk-fed operation such as incremental SHA-256:

1. The native adapter opens the file using the platform's authorized API.
2. The native adapter reads a bounded chunk.
3. The chunk is passed to a Rust hash context through `update`.
4. The native adapter repeats until EOF, cancellation, or I/O error.
5. Rust finalizes the digest.
6. The native adapter closes its own stream/handle.

This keeps file permission and stream lifecycle inside the host application while reusing the same hash implementation.

The PoC must benchmark chunk sizes and call overhead. Do not choose a universal chunk size based only on intuition. The implementation should select a practical bounded size after measurements and keep it configurable where justified.

### 9.3 Cancellation

For a chunk-fed operation, the host can stop reading and destroy or explicitly abort the operation context. The contract must distinguish:
- cancellation requested by the host;
- cancellation accepted by the operation;
- operation finalized;
- digest/result unavailable because the operation was cancelled.

Do not return a partial digest as if it were a valid final hash.

For future long-running core-owned operations, prefer an opaque operation handle with status polling or an explicit event queue before introducing callbacks. Any async FFI design requires a separate PoC covering cancellation, callback lifetime, shutdown, and thread-affinity.

### 9.4 Thread safety

- Do not assume a native UI thread is safe for blocking operations.
- A handle is not thread-safe unless documented and tested.
- Do not share a JNI `JNIEnv` across threads.
- Do not retain JNI local references after the native call returns.
- Any future global JNI reference must have an explicit lifetime and release path.
- Native threads that attach to the JVM must follow attach/detach requirements.
- Do not call host UI APIs from arbitrary Rust worker threads.
- Avoid invoking host callbacks while holding Rust locks.
- Document reentrancy and shutdown semantics.

Android's JNI guidance distinguishes thread-local `JNIEnv` and local/global reference lifetimes; the Android adapter must follow those rules.

## 10. Platform-specific integration rules

### 10.1 Windows — C# / WinUI 3

Recommended path:
- Build the Rust FFI facade as a native dynamic library for each supported Windows architecture.
- Publish a C header describing only the stable ABI.
- Consume the functions from C# through P/Invoke.
- Prefer .NET source-generated `LibraryImport` when the chosen .NET target and signature allow it; use another supported P/Invoke declaration when required by the toolchain or signature constraints.
- Keep managed wrappers responsible for safe `SafeHandle`-style lifetime management where appropriate.
- Keep Windows file APIs, permissions, dialogs, and UI in the C# platform layer.

PoC requirements:
- Validate architecture-specific native library loading.
- Validate `LibraryImport`/P/Invoke type mappings and native calling convention.
- Validate opaque handle disposal and repeated create/destroy.
- Validate UTF-8 input/output and buffer-too-small behavior.
- Validate exceptions and error conversion do not cross the native boundary.
- Validate app shutdown while an operation context exists.

### 10.2 Linux — Rust / GTK4 / Libadwaita

Recommended path:
- Use Rust crates directly for shared domain functionality.
- Keep GTK/GIO and Linux-specific integration in the Linux application and platform adapter modules.
- Do not add a C ABI bridge merely for internal Rust-to-Rust calls.
- Keep provider-aware GIO integration separate from assumptions about POSIX paths.
- Use the same domain contract tests as the other platforms.

A C ABI may still be built for external integrations or future plugin interfaces, but that is not required for the initial Linux application.

PoC requirements:
- Validate crate boundaries and dependency direction.
- Validate shared domain code can be consumed without importing GTK types.
- Validate GIO/provider references can be mapped without losing URI/provider identity.
- Validate testability using fake provider adapters.

### 10.3 Android — Kotlin / Jetpack Compose / JNI

Recommended path:
- Build the Rust core as an Android native library for each supported ABI.
- Expose a thin JNI-facing interface to Kotlin.
- Keep Android-specific storage access and stream management in Kotlin.
- Kotlin invokes native operations from an appropriate background execution context, not from the main thread for long-running work.
- Use explicit typed result mapping.
- Avoid persistent callbacks from Rust into Kotlin in the first implementation.

JNI requirements:
- A `JNIEnv` is valid only for the current attached thread; it must not be shared across threads.
- JNI local references are scoped to the native call/thread; do not retain them after return.
- Global references require explicit creation, lifetime management, and deletion.
- Avoid creating excessive local references in loops.
- Native threads that attach to the JVM must detach before exit.
- Enable/check JNI diagnostics during development and testing where available.
- Do not use raw Java/Kotlin object references as stable native IDs.

PoC requirements:
- Validate native library loading for each supported Android ABI.
- Validate JNI registration and Kotlin signatures.
- Validate large input buffer/chunk processing without excessive copies.
- Validate local-reference cleanup and repeated calls.
- Validate execution from a background dispatcher.
- Validate operation cancellation and Activity/process lifecycle behavior.
- Validate no native operation attempts to bypass SAF permissions.

### 10.4 macOS — SwiftUI / AppKit / Swift

Recommended path:
- Build the Rust FFI facade as a native library for each supported macOS architecture/distribution target.
- Publish and maintain a C header.
- Import the header into Swift using the supported C interoperability mechanism and module configuration.
- Add a thin Swift wrapper that maps opaque handles and status codes into safe Swift types.
- Keep security-scoped bookmark lifecycle, file coordination where required, and FileManager operations in the macOS adapter.
- Keep Swift concurrency and UI dispatch in Swift.

PoC requirements:
- Validate header import and symbol linking.
- Validate opaque handle lifetime under Swift ARC.
- Validate error mapping into typed Swift errors/results.
- Validate UTF-8 and buffer behavior.
- Validate sandboxed file access remains owned by the macOS adapter.
- Validate signing and packaging of the native library with the application.

## 11. ABI versioning and compatibility

The FFI facade must expose an ABI version query.

Versioning policy:
- Additive, backward-compatible functions or fields may be introduced only when old hosts can safely ignore them.
- Removing or changing the meaning/type/layout of an existing public symbol is a breaking change.
- Breaking changes require an ABI major version increment and coordinated host updates.
- New structure fields must follow the documented size/version rules.
- The host must check the ABI version at startup or library initialization before using unsupported functions.
- Native binaries and headers must be released as a matched artifact set.
- Public API changes require contract tests for all host languages.

Do not treat the Rust crate version as the FFI ABI version. They serve different purposes.

## 12. Build, packaging, and supply chain

- Build native libraries for explicitly supported OS/architecture targets.
- Do not commit compiled native binaries as the source of truth.
- Keep headers and generated bindings synchronized.
- Record compiler, linker, SDK, and target triple used by CI.
- Keep debug symbols and release artifacts under the release policy.
- Sign/notarize application packages as required by each platform.
- Scan native dependencies and generated artifacts.
- Do not load a native library from an untrusted writable directory.
- Avoid runtime download of executable native libraries.
- Treat native library search paths as a security boundary.
- Verify hashes/signatures for released artifacts.

## 13. Testing and validation

### 13.1 Contract test suite

The same behavioral contract must be exercised from each host:
- ABI version query;
- create/destroy handle;
- null/invalid input;
- invalid and stale handle;
- zero-length buffer;
- undersized output buffer;
- valid UTF-8 and invalid UTF-8;
- maximum accepted input size and size limit rejection;
- repeated calls;
- operation state and cancellation;
- structured error mapping;
- process shutdown and resource release.

### 13.2 Memory and lifecycle tests

- Repeated create/use/destroy cycles.
- Destroy after success, failure, and cancellation.
- No use after destroy in host wrappers.
- No allocator mismatch.
- No retained host pointer after call completion.
- No leaked JNI global references.
- No JNI local reference exhaustion in loops.
- No callback or UI access from unexpected threads.
- Native sanitizer/debug tooling where supported.

### 13.3 Performance tests

Measure:
- FFI call overhead for small calls;
- streaming throughput at several chunk sizes;
- memory overhead per operation;
- host-to-Rust data copy count;
- large file hashing time;
- concurrency behavior;
- startup/library load impact.

Performance must be compared to a native host-language implementation and direct Rust implementation. If the FFI path introduces unacceptable overhead, revise the batch/chunk interface rather than hiding the result.

### 13.4 Exit criteria

This ADR may move to `Accepted` when:
- Windows, Android, and macOS PoCs can call the same representative Rust domain operation;
- Linux consumes the same domain behavior directly in Rust;
- ownership and destruction are deterministic and documented;
- invalid inputs return safe errors rather than crashing;
- panic/exception boundary behavior is tested;
- threading and cancellation behavior is understood;
- the streaming test demonstrates acceptable throughput and bounded memory;
- the public ABI versioning strategy is tested;
- the Technical Lead and Product Owner approve the final contract.

## 14. Implementation rules for coding agents

While this ADR is `Proposed`:

- Treat the integration choices as PoC targets only.
- Do not expose Rust `String`, `Vec`, `PathBuf`, references, traits, or Rust ABI types to C#/Kotlin/Swift.
- Do not write a broad FFI API before one vertical slice has been proven.
- Do not add Rust-to-host callbacks in the initial PoC.
- Do not retain host pointers or JNI local references after the documented call lifetime.
- Do not share `JNIEnv` across threads.
- Do not allow panic/exception unwinding across the boundary.
- Do not assume FFI calls are thread-safe by default.
- Do not set the ABI to `Accepted` automatically.
- Record any deviation in a proposed ADR amendment or a new ADR.

After acceptance:
- Keep the public ABI small and versioned.
- Generate or validate host bindings from the maintained header/contract.
- Add contract tests to every host-language wrapper.
- Treat ABI changes as coordinated multi-platform changes.

## 15. Revisit conditions

Revisit this ADR if:
- a higher-level binding generator proves materially safer and easier to maintain;
- JNI implementation or Android ABI packaging proves unsuitable;
- P/Invoke or Swift C interop cannot meet the required compatibility goals;
- a callback/event model becomes necessary for a future feature;
- FFI overhead is unacceptable for a specific workload;
- a process boundary becomes necessary for isolation or reliability.

Changes must be recorded in a new ADR that supersedes this one. Do not silently change the public contract.

## 16. References

- Rustonomicon — FFI and unwinding: https://doc.rust-lang.org/nomicon/ffi.html
- Rust Reference — External blocks and ABI: https://doc.rust-lang.org/reference/items/external-blocks.html
- Android Developers — JNI tips: https://developer.android.com/ndk/guides/jni-tips
- Microsoft Learn — P/Invoke source generation: https://learn.microsoft.com/dotnet/standard/native-interop/pinvoke-source-generation
- Apple Developer Documentation — Imported C and Objective-C APIs: https://developer.apple.com/documentation/swift/imported-c-and-objective-c-apis
- ADR-0001: Native Platform Strategy.
- ADR-0002: Rust Shared Core.
- ADR-0005: File Provider Abstraction.
- `AGENTS.md`.
- `Platform-Support-Matrix.md`.
- `Security-Architecture.md`.

---

## Approval

| Role | Name | Decision | Date |
|---|---|---|---|
| Product Owner | TBD | Pending | TBD |
| Technical Lead | TBD | Pending | TBD |
| Rust/Core Engineering Review | TBD | Pending | TBD |
| Windows Engineering Review | TBD | Pending | TBD |
| Android Engineering Review | TBD | Pending | TBD |
| macOS Engineering Review | TBD | Pending | TBD |
