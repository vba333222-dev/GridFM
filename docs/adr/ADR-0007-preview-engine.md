# ADR-0007: Preview Engine

| Field | Value |
|---|---|
| ADR ID | ADR-0007 |
| Title | Preview Engine |
| Product | GRID File Manager |
| Status | Proposed |
| Date | 2026-11-14 |
| Decision owners | Product Owner and Technical Lead |
| Related ADRs | ADR-0001 Native Platform Strategy; ADR-0002 Rust Shared Core; ADR-0003 FFI Integration; ADR-0005 File Provider Abstraction; ADR-0006 Indexing Strategy; ADR-0008 Crypto Strategy |
| Related documents | Product Blueprint; MVP-Scope.md; SRS.md; Technical Architecture; Security Architecture; Platform-Support-Matrix.md; Testing-Strategy.md; AGENTS.md |

> **Status note:** This ADR establishes the preview architecture and staged format policy. It does not approve a particular rendering library for production. Library selection requires a format-specific PoC, security review, licensing review, and platform packaging review.

---

## 1. Context

GRID File Manager is expected to preview many kinds of user files without requiring users to open a separate application for every inspection task.

The long-term product vision includes:
- plain text, source code, and Markdown;
- PDF and office documents;
- common raster and professional image formats;
- RAW photographs and metadata;
- audio and video;
- design formats such as PSD, AI, Sketch, and Figma exports;
- CSV and other large data files;
- selected 3D formats such as GLB/glTF and STL;
- archive contents.

These formats have different parsing, rendering, licensing, performance, and security requirements. A plain text file is not equivalent to a PDF parser, a ZIP decompressor, a video decoder, or a proprietary design-document renderer.

Previewing is also a security boundary. A file may be malformed, deliberately crafted, extremely large, recursively nested, compressed to an extreme ratio, or designed to exploit a parser. A preview system must not execute scripts, macros, embedded programs, or active content. It must not make the file manager's main UI process unnecessarily vulnerable to untrusted documents.

The MVP scope has already limited the first release:
- text, code, and Markdown preview;
- basic ZIP listing and extraction with archive safety controls;
- no advanced PDF/Office rendering;
- no OCR, AI, semantic document analysis, or AI-based background removal.

This ADR defines a modular preview architecture that can expand later without making all format handlers part of one large trusted process.

## 2. Decision drivers

1. Treat all user-selected files as untrusted input.
2. Never execute macros, scripts, embedded executables, or active document content during preview.
3. Keep the MVP narrow and releasable.
4. Preserve native UI and platform-specific capabilities.
5. Isolate complex parsers and decoders from the main application process where practical.
6. Enforce limits on memory, CPU time, file size, output size, recursion, and decompression.
7. Support streaming and virtualized rendering for large files.
8. Avoid loading whole files into memory unless the format and size are explicitly bounded.
9. Do not modify original files during preview.
10. Make renderer dependencies replaceable and independently reviewable.
11. Evaluate format coverage, fidelity, accessibility, performance, maintenance, and licensing separately.
12. Avoid a large dependency bundle before demand is validated.

## 3. Options considered

### Option A — Delegate every preview to the operating system or associated application

**Advantages**
- Reuses installed platform renderers and viewers.
- Can reduce GRID's bundled dependencies.
- May provide familiar behavior for supported formats.
- Native APIs can be more efficient on their own platform.

**Disadvantages**
- Coverage differs significantly by platform and installed applications.
- Preview behavior and fidelity may not be consistent.
- External handlers may show dialogs or launch active content.
- The application cannot assume that a handler is installed or safe.
- File access may be affected by sandbox boundaries and temporary-file handling.
- GRID has limited control over resource limits, parser isolation, and output semantics.

**Assessment:** Not selected as the only preview strategy. Native preview facilities may be optional platform adapters for specific later formats after security and behavior validation.

### Option B — Bundle one universal rendering engine for every file type

**Advantages**
- Could provide more consistent behavior across platforms.
- A single plugin/renderer API may simplify dispatch.
- Common caching and output handling can be centralized.

**Disadvantages**
- No single engine reliably covers all required formats.
- The dependency may become large and complex.
- Licensing may differ by optional codec or parser.
- A single engine creates a broad attack surface and a single failure domain.
- Specialized formats often need separate decoders or vendor SDKs.

**Assessment:** Rejected. GRID will use a modular format-handler architecture rather than a universal renderer.

### Option C — Modular preview pipeline with native adapters and format-specific handlers

**Advantages**
- Each handler has a narrow format responsibility.
- The product can ship only handlers needed for the current release.
- Platform-native rendering can be used when it is demonstrably appropriate.
- Complex parsers can be isolated and resource-limited.
- Libraries can be selected and licensed independently.
- Unsupported formats can fall back to metadata and explicit external-open actions.

**Disadvantages**
- Requires a handler registry, common result contract, and lifecycle management.
- More than one rendering strategy must be tested.
- Format support may differ across platform releases.
- Isolation and IPC add implementation complexity for advanced handlers.

**Assessment:** Selected.

## 4. Decision

GRID File Manager will use a **modular, read-only preview pipeline** with:
1. provider-aware input access;
2. conservative file-type detection;
3. a policy and capability gate;
4. a format-specific preview handler;
5. bounded and, where practical, isolated parsing/decoding;
6. a normalized preview result;
7. native UI presentation;
8. controlled cache and temporary-file management.

The architecture must not require every format handler to use the same rendering library or the same implementation language.

### 4.1 High-level pipeline

```text
User selects Preview
        |
        v
Provider Adapter
  - validates reference
  - validates permission
  - opens read stream / scoped URL
        |
        v
Type Detection
  - extension hint
  - provider MIME hint
  - bounded signature sniffing
        |
        v
Preview Policy Gate
  - format supported?
  - size / resource limits?
  - handler allowed on this platform?
  - isolation available?
        |
        v
Format Handler
  - text/code/Markdown
  - archive
  - image/PDF/media/design (later)
        |
        v
Normalized Preview Result
  - text / document model
  - page or tile stream
  - image surface
  - metadata / warnings
        |
        v
Native UI Presentation
  - read-only
  - accessible controls
  - explicit external-open action
```

This is a logical architecture. Individual format handlers may use a worker process, a native framework, a Rust library, or another reviewed implementation.

### 4.2 Responsibilities

| Component | Responsibility |
|---|---|
| Provider adapter | Authorized input access, stream/URL lifecycle, reference revalidation |
| Type detector | Identify likely format using multiple signals; do not trust extension alone |
| Policy gate | Decide whether format/size/handler/platform is allowed |
| Handler registry | Map supported format families to installed handlers and versions |
| Format handler | Parse or decode input and produce bounded preview output |
| Isolation supervisor | Apply process/resource limits, timeout, cancellation, and crash handling where available |
| Preview result model | Carry output, warnings, metadata, dimensions/pages, and truncation state |
| Native preview UI | Render output using native controls and accessibility APIs |
| Cache manager | Store only approved derived preview artifacts with bounded lifetime and size |

### 4.3 Preview is read-only

- Preview must not modify the original file.
- An annotation, highlight, conversion, signature placement, or sanitization action is a separate feature with a separate save/export flow.
- Preview must not execute scripts, macros, formulas, embedded executables, or active content.
- External links and embedded resources must not be fetched automatically.
- Opening the file in an associated application is a separate, explicit user action.
- The previewer must not silently save a transformed copy over the source.

## 5. Format support policy

GRID must publish a format support matrix per release. File extensions alone do not establish support. The application should use extension, provider content type, and bounded signature inspection as independent hints, then apply a conservative policy.

### 5.1 MVP support

| Format family | MVP commitment | Behavior |
|---|---|---|
| Plain text | Supported | Bounded streaming decode; display truncation/encoding warnings |
| Source code | Supported | Text preview with syntax highlighting where available; never compile or execute |
| Markdown | Supported | Safe Markdown rendering; raw HTML disabled or sanitized; remote resources disabled by default |
| ZIP | Supported for listing and extraction | Read archive entries and extract through the safe extraction pipeline |
| Unknown binary | Metadata-only fallback | Show type/size/basic metadata and offer explicit external open |
| Encrypted/password-protected ZIP | Not committed for MVP | May report unsupported; do not prompt/store password until a separate security design exists |

**Important:** The `MVP-Scope.md` is the scope authority. A new format must not be added to MVP merely because a library can technically decode it.

### 5.2 Later format candidates

| Format family | Roadmap direction | Key considerations |
|---|---|---|
| PDF | P1 | Page rendering, text selection, large documents, malformed document isolation |
| DOCX/XLSX/PPTX and ODT | P1/P2 | ZIP/XML parsing, macros/embedded content policy, layout fidelity, formula behavior |
| Common raster images | P1 | JPEG/PNG/WebP and orientation/color profile handling |
| HEIC/HEIF, AVIF, TIFF, JXL | P1/P2 | Codec availability, platform differences, licensing, memory use |
| RAW camera formats | P1/P2 | Format/brand coverage, metadata, color pipeline, preview quality |
| Audio/video | P2 | Decoder/codec licensing, streaming, thumbnails, metadata and resource budgets |
| CSV/log | P1 | Streaming, delimiter detection, encoding, virtual scrolling, very wide/large rows |
| Parquet | P2 | Columnar reads, schema, predicate/column selection, bounded memory |
| PSD/AI/EPS/Sketch/Figma exports | P2/P3 | Partial fidelity, proprietary specifications, vendor dependencies |
| GLB/glTF and STL | P2 | Safe resource loading, external asset references, GPU/resource limits |
| EPUB | P2 | Container parsing, HTML/CSS sanitization, scripts and external resources |

Support must be stated as:
- **Supported:** tested and committed for the current release/platform.
- **Limited:** supported with explicit format/size/feature constraints.
- **Metadata only:** preview handler unavailable; metadata is shown.
- **Unsupported:** no preview; user may choose an external application.
- **Experimental:** not a production compatibility commitment.

## 6. Type detection and handler selection

### 6.1 Multiple signals

The type detector may use:
- filename extension;
- provider-reported MIME/content type;
- a bounded number of header/signature bytes;
- explicit user choice for ambiguous content.

No single signal is authoritative:
- extensions can be wrong or deliberately spoofed;
- MIME type may be absent or provider-supplied;
- signature sniffing can be ambiguous;
- polyglot files can satisfy more than one format signature.

For ambiguous or conflicting detection, GRID should use the safer handler, limit behavior, or fall back to metadata-only preview. It must not guess a high-risk parser based only on a filename.

### 6.2 Handler registration

A handler registration should define:
- supported format identifiers/extensions;
- accepted signature/MIME hints;
- supported platform targets;
- maximum input size or streaming policy;
- output type;
- resource limits;
- isolation mode;
- library and version;
- license and notice requirements;
- known format limitations;
- test corpus and security regression status.

Handler selection must be deterministic and auditable. Do not allow an untrusted file to load an arbitrary library, plugin, script, or executable.

### 6.3 Fallback behavior

When no handler is available:
- show the file's available metadata;
- explain why preview is unavailable where possible;
- offer a separate explicit `Open with...` action supported by the OS;
- never download or install a handler automatically;
- never execute the file as a preview fallback.

## 7. Text, code, and Markdown design

### 7.1 Text decoding

- Use streaming or bounded reads.
- Handle UTF-8 and BOM-aware encodings as a minimum; additional encodings require a documented detection/selection policy.
- If decoding is uncertain or invalid, show a warning and offer a safe alternative such as raw/hex preview only if that feature is implemented.
- Set limits for line length, file size, total decoded characters, and rendering time.
- Support large text files through windowed/streaming reads where practical.
- Avoid loading multi-gigabyte logs into memory.
- Preserve the source file; preview must never normalize or rewrite line endings.

### 7.2 Code preview

- Syntax highlighting is presentation only.
- Never execute, compile, evaluate, or import source code.
- Do not run language servers or build tools automatically from opening a preview.
- Links/import references in source code must not trigger network access.
- Very long lines and pathological inputs must be bounded to avoid rendering stalls.

### 7.3 Markdown preview

- Disable raw HTML by default, or sanitize it with a narrowly configured allowlist.
- Disable JavaScript and active content.
- Do not load remote images, stylesheets, fonts, scripts, or other network resources by default.
- Restrict local file links to an explicit user action and an authorized scope.
- Treat `file:`, `javascript:`, `data:`, custom schemes, and external links conservatively.
- Prevent embedded content from escaping the preview container.
- Use a native-rendered document model where practical instead of a fully privileged embedded webview.
- If a webview is used, disable file access, arbitrary navigation, script execution, and unneeded bridges; use a restrictive content security policy and platform-specific security configuration.

A Markdown preview must not become an execution surface for HTML or JavaScript.

## 8. Archive preview and extraction

Archive processing is an especially important security boundary because a small compressed file may expand to enormous output or contain hostile paths.

### 8.1 MVP behavior

The MVP archive feature is limited to ZIP listing and extraction subject to safety checks.

The archive previewer should:
- list entries without extracting them;
- show entry name, apparent size, compressed size where available, type, and warnings;
- display encrypted/unsupported entries as such;
- avoid executing or opening an entry automatically;
- allow user selection of entries for extraction where supported;
- preview extraction impact before a broad operation.

### 8.2 Safe extraction requirements

Before writing any entry:
1. Validate the archive entry name and encoding.
2. Reject absolute paths, UNC paths, drive-qualified paths, device paths, and path traversal components such as `..`.
3. Normalize separators and validate the final target remains inside the user-selected destination.
4. Detect duplicate/colliding output names, including case-insensitive collisions on relevant filesystems.
5. Reject or safely handle symlink, hard-link, special-device, and other non-regular entries; the MVP should default to not creating links or special files.
6. Check destination permissions and free-space constraints where available.
7. Apply per-entry and total extraction size limits.
8. Apply entry-count, nesting, compression-ratio, and time/resource limits.
9. Use an explicit conflict policy; never overwrite silently.
10. Write through a staging/temporary path where practical, then commit safely.
11. Clean up incomplete output on failure when safe, and report any cleanup that could not be completed.

Path containment must be checked using the actual normalized destination and filesystem semantics, not a naive string-prefix check.

### 8.3 ZIP bomb and resource limits

The implementation must limit:
- total expanded bytes;
- per-entry expanded bytes;
- number of entries;
- directory nesting depth;
- compression ratio or other suspicious expansion heuristics;
- parser CPU time;
- wall-clock extraction duration;
- memory and buffer usage.

Exact thresholds are open and must be established through tests and user needs. Do not claim a universal safe compression-ratio threshold. A file below a ratio threshold can still consume excessive resources, and a legitimate archive may have a high ratio. Multiple limits and cancellation are required.

### 8.4 Archive limitations

- The MVP does not promise support for every ZIP extension, encryption method, split archive, malformed archive, or ZIP64 edge case until tested.
- Password-protected/encrypted archive support is not committed for MVP.
- Extraction of symlinks, hard links, device nodes, sockets, or other special entries is not part of the MVP commitment.
- A failed extraction must report partial output; it must not claim that nothing was written if files were already created.
- Archive entries are untrusted input and must not be extracted outside the selected destination.

### 8.5 Candidate archive library

`libarchive` is a candidate for evaluation because it provides streaming access to several archive formats and is distributed under a New BSD license. This does not mean GRID has selected it or that every format in the library will be enabled. The team must evaluate build footprint, supported ZIP features, security advisories, API behavior, and licensing notices before adoption. citeturn141593search2turn141593search11

A Rust-native ZIP library may also be evaluated. The decision must compare maintenance, license, fuzzing history, ZIP64/encryption behavior, streaming, and platform build requirements.

## 9. Later renderer and decoder candidates

The following are evaluation candidates, not approved dependencies.

| Format family | Candidate(s) | Current licensing/engineering note | Decision |
|---|---|---|---|
| PDF | PDFium; native platform preview APIs; other renderer only after review | Chromium's third-party license inventory lists PDFium with Apache-2.0 and BSD-3-Clause components; dependency tree and notices must be audited | Evaluate for P1 PoC; not selected |
| PDF alternative | MuPDF | Current upstream documentation describes AGPL licensing with commercial licensing available | Do not adopt without explicit open-source compliance or commercial license decision |
| Image | libvips; native ImageIO/WIC/GdkPixbuf paths | libvips is LGPL-2.1-or-later and supports a broad image-format set, but actual codec build configuration and transitive dependencies matter | Candidate; per-platform benchmark required |
| Audio/video | FFmpeg or OS-native media frameworks | FFmpeg is primarily LGPL-2.1-or-later, but enabling GPL components changes the licensing obligations; nonfree options can make builds undistributable | Defer; feature-specific build and legal review required |
| Archive | libarchive; reviewed Rust ZIP crate | libarchive is New BSD; supported format and security profile still need verification | Evaluate for MVP ZIP PoC |
| macOS native preview | Quick Look | Provides system preview for common types including PDFs, images, text, audio/video, and Office/iWork documents | Optional macOS-specific adapter for later formats; not a cross-platform contract |
| Windows native preview | Windows preview handler ecosystem | Microsoft guidance says scripts/macros in previewed files should be blocked and previews should be low-resource | Optional later integration; handler trust and hosting isolation require review |

The legal status of a library is not determined by its headline license alone. The team must inspect the exact version, build options, linked codecs, generated artifacts, bundled fonts, and transitive dependencies used in GRID.

Sources:
- PDFium's license file and Chromium's third-party inventory: citeturn116839search8turn116839search1
- MuPDF current license terms: citeturn141593search7turn141593search9
- libvips license and supported formats: citeturn141593search5turn141593search14
- FFmpeg license and optional GPL/nonfree build components: citeturn141593search0turn141593search1
- Apple Quick Look coverage: citeturn116839search2

## 10. Isolation and resource controls

### 10.1 Threat model

Preview handlers may process:
- files downloaded from the internet;
- files received through email or messaging;
- removable media;
- documents created by untrusted applications;
- corrupted or malicious archives;
- files deliberately crafted to exploit parser bugs or exhaust resources.

Memory-safe language use does not eliminate parser vulnerabilities, decompression bombs, logic errors, or denial-of-service conditions.

### 10.2 Isolation policy

- Simple bounded text decoding may run in a carefully controlled worker context, but it must still have input and output limits.
- Complex document, image, media, and archive parsers should run out of the main UI process where practical.
- Desktop implementations should prefer a separate helper process with least privilege and OS sandboxing where available.
- A worker thread is not a security boundary.
- Android process separation alone is not automatically a strong sandbox if the process shares the same application UID and permissions; use OS sandbox controls and strict native parser boundaries.
- If a platform cannot provide practical isolation for a complex handler, the handler must have stricter limits and may be deferred rather than silently running with unrestricted access.
- Parser workers must not have unnecessary network access.
- Parser workers must not receive broad filesystem access when a read-only stream or scoped temporary input is sufficient.
- Worker crashes must not crash the main file-manager process.
- The parent process must validate output size/type and treat worker output as untrusted.

### 10.3 Resource limits

Each handler registration must define:
- maximum accepted input size or streaming mode;
- maximum decoded output size;
- memory budget;
- CPU/time budget;
- recursion/nesting limit;
- maximum number of pages/entries/frames/objects;
- cancellation mechanism;
- temporary storage quota;
- isolation mode;
- behavior when limits are exceeded.

Thresholds are per handler and platform and must be measured. Do not copy one universal size/time limit across text, PDF, image, video, and archive formats.

### 10.4 Temporary files

If a handler requires a seekable local file:
- create it in an application-private temporary directory;
- use random, non-guessable names;
- use restrictive permissions;
- do not follow attacker-controlled symlinks;
- enforce quota and expiry;
- delete on success, failure, cancellation, and startup cleanup;
- do not place temporary copies next to the original by default;
- do not expose the temporary path in user-facing logs;
- avoid copying the entire file when the provider supports a safe stream or random access.

A temporary preview copy is not a user backup and must not be presented as one.

## 11. Preview result and UI contract

A handler returns a normalized preview result. The exact ABI/domain shape will be defined during implementation, but it should include:

- format identifier and handler version;
- result type (text, Markdown model, archive listing, raster surface, page/tile stream, metadata-only);
- display metadata (dimensions, page count, duration, encoding, etc. where available);
- warnings and detected limitations;
- truncation/partial-render state;
- resource-limit status;
- source freshness/verification information;
- cancellation/error status;
- cacheability and cache key inputs.

The native UI is responsible for presentation and accessibility. It must not assume a preview result is complete if the handler reports truncation or partial rendering.

## 12. Caching and invalidation

- Preview cache is derived data, not the source of truth.
- Cache keys must include provider-aware reference identity and an appropriate freshness/version token.
- Do not key only by file name or path.
- When reliable provider version/ETag/modified metadata is absent, cache behavior must be conservative and may require revalidation or short expiry.
- Cache entries must be invalidated after provider change events, reconciliation, reference relink, or detected source mutation.
- Cache size and lifetime must be bounded.
- User must be able to clear preview cache without deleting source files or durable metadata.
- Sensitive previews must not be written into world-readable locations.
- Cloud sync must not automatically include preview cache.
- Cache content must be considered potentially sensitive, even if it is only a thumbnail or rendered page.

## 13. Accessibility and UX requirements

- Native preview controls must support keyboard navigation where appropriate.
- Text must support selection and copy within the applicable permission and UX model.
- Zoom and fit controls must be accessible and predictable.
- Page/entry navigation must expose state to assistive technologies.
- Large-file previews must communicate loading, truncation, and partial results.
- Errors must explain whether preview is unsupported, blocked by policy, failed, or limited by resource constraints.
- Color must not be the only way to communicate warnings or file type.
- Preview must not unexpectedly open external applications.
- The user's original file must remain unchanged.

## 14. Testing and validation

### 14.1 Test corpus

Maintain a curated test corpus containing:
- ordinary valid files for every supported format;
- malformed and truncated inputs;
- extension/MIME/signature mismatches;
- very large files;
- zero-length files;
- files with long and unusual names;
- Unicode edge cases;
- nested and encrypted archives;
- ZIP traversal entries;
- symlink/special archive entries;
- high expansion-ratio archives;
- parser crash and timeout cases;
- Markdown with raw HTML, JavaScript URLs, remote images, and local file references;
- files with embedded scripts/macros or active content;
- files with metadata and thumbnails containing sensitive data.

Do not use confidential user files as shared test fixtures. Use synthetic or appropriately licensed samples.

### 14.2 Required tests

- No script or macro execution during preview.
- No automatic remote network requests.
- No write to the original file.
- MIME/extension/signature mismatch handling.
- Text decoding and truncation.
- Huge line and huge file behavior.
- Markdown raw HTML and URL sanitization.
- Archive path traversal rejection.
- Absolute/UNC/drive path rejection.
- Symlink/hard-link/special file policy.
- Duplicate output path and case-collision handling.
- Zip bomb/resource quota behavior.
- Cancellation and partial extraction cleanup.
- Renderer timeout and process crash.
- Invalid worker output.
- Cache invalidation after source change.
- Temporary file cleanup after crash/restart.
- Platform-specific sandbox and permission behavior.
- Dependency vulnerability and license scan.

### 14.3 Release gates

A format is supported in a release only when:
- its handler and exact version/configuration are recorded;
- license and notices are approved;
- test corpus and malformed-input tests pass;
- resource limits are set and exercised;
- isolation approach is documented;
- platform packaging includes required native dependencies;
- accessibility and UI behavior are validated;
- known limitations are published.

## 15. Consequences

### 15.1 Positive consequences

- The MVP remains focused and easier to secure.
- Complex format support can be added incrementally.
- Parser and decoder choices can be evaluated independently.
- Preview does not become a mechanism for executing active content.
- Library licensing and transitive dependency risks are visible before adoption.
- Large files can be handled through streaming, paging, and bounded resources.
- Native UI remains consistent with ADR-0001.

### 15.2 Negative consequences and trade-offs

- The MVP will preview fewer formats than some general-purpose file managers.
- Advanced previews may differ by platform.
- Process isolation adds build, IPC, and packaging work.
- Format-handler maintenance and security updates become ongoing responsibilities.
- Some proprietary formats may remain metadata-only or require external applications.
- Library license constraints may rule out otherwise technically attractive options.

These trade-offs are accepted to preserve MVP scope, security, and product maintainability.

## 16. Validation plan

The first preview PoC should prove only the MVP formats:

1. Open a user-authorized text/code file through the provider adapter.
2. Stream and decode within bounded memory.
3. Display long files without loading the whole file.
4. Render Markdown with raw HTML and remote resources disabled.
5. List ZIP entries without extraction.
6. Extract selected ZIP entries into a user-selected destination using traversal/collision/resource controls.
7. Confirm original file remains unchanged.
8. Confirm malformed text/archive does not crash the main UI process.
9. Confirm cancellation, timeout, and cleanup behavior.
10. Confirm the chosen archive library builds and passes license/dependency review on all target platforms.

A later PDF/image/media PoC must be a separate scope and compare candidate renderers on:
- representative file corpus;
- rendering fidelity;
- cold/warm startup;
- memory and CPU;
- very large file behavior;
- malformed-input stability;
- sandbox/worker feasibility;
- platform build support;
- transitive dependency and license obligations.

### Acceptance criteria

This ADR may move to `Accepted` when:
- MVP handler boundaries and result contract are implemented;
- text/code/Markdown preview remains read-only and bounded;
- Markdown cannot execute active HTML/JavaScript or load remote resources by default;
- ZIP listing/extraction passes traversal and resource-limit tests;
- malformed input cannot crash the main UI process in the supported preview path, or the remaining risk is explicitly accepted with a documented mitigation;
- the archive library and all bundled dependencies pass license/security review;
- the Product Owner and Technical Lead approve the format support matrix.

## 17. Implementation rules for coding agents

While this ADR is `Proposed`:

- Implement only the formats committed by `MVP-Scope.md`.
- Do not add PDF, Office, RAW, PSD, AI, video, 3D, OCR, or AI preview to MVP without scope approval.
- Do not execute scripts, macros, formulas, or embedded active content.
- Do not render Markdown raw HTML or load remote resources by default.
- Do not trust file extensions or MIME types alone.
- Do not parse complex untrusted formats inside the main UI process without an explicit reviewed exception.
- Do not treat a worker thread as process isolation.
- Do not extract archive entries without path containment and resource limits.
- Do not silently overwrite extraction destinations.
- Do not modify original files during preview.
- Do not add a library before license, transitive dependency, platform build, and security review.
- Do not claim a format is supported merely because a library advertises it.
- Do not mark this ADR `Accepted` automatically.

After acceptance:
- Keep each handler modular and registered through an explicit format/capability contract.
- Maintain test corpus and dependency/license inventory.
- Add malformed-input and regression cases for every parser vulnerability or crash.
- Update the published format matrix for each release.

## 18. Revisit conditions

Revisit this ADR if:
- a new format family becomes an approved MVP requirement;
- platform-native preview APIs provide materially better security or fidelity;
- a renderer's licensing or maintenance status changes;
- process isolation is unavailable or inadequate on a target platform;
- performance measurements show that the current handler model is insufficient;
- preview editing, annotation, OCR, or export becomes part of the committed scope;
- new security research identifies a significant weakness in an adopted parser.

Any new decision must be recorded in a superseding ADR or an approved amendment. Do not silently change the support commitment.

## 19. References

- Microsoft Learn — Preview Handler Guidelines: https://learn.microsoft.com/en-us/windows/win32/shell/preview-handler-guidelines
- Apple Developer Documentation — Quick Look: https://developer.apple.com/documentation/quicklook
- Apache Tika — Security Model and parser isolation: https://tika.apache.org/security-model.html
- libarchive — Supported formats and New BSD license: https://www.libarchive.org/
- PDFium upstream license: https://pdfium.googlesource.com/pdfium/+/main/LICENSE
- Chromium third-party license inventory (PDFium): https://chromium.googlesource.com/chromium/src/+/HEAD/tools/licenses/licenses.py
- MuPDF licensing: https://mupdf.readthedocs.io/en/latest/license.html
- libvips — Features, formats, and LGPL license: https://www.libvips.org/
- FFmpeg — Licensing and build configuration: https://www.ffmpeg.org/legal.html
- ADR-0001: Native Platform Strategy.
- ADR-0002: Rust Shared Core.
- ADR-0003: FFI Integration.
- ADR-0005: File Provider Abstraction.
- ADR-0006: Indexing Strategy.
- ADR-0008: Crypto Strategy.
- `MVP-Scope.md`.
- `Security-Architecture.md`.
- `Platform-Support-Matrix.md`.
- `Testing-Strategy.md`.
- `AGENTS.md`.

---

## Approval

| Role | Name | Decision | Date |
|---|---|---|---|
| Product Owner | TBD | Pending | TBD |
| Technical Lead | TBD | Pending | TBD |
| Rust/Core Engineering Review | TBD | Pending | TBD |
| Security Review | TBD | Pending | TBD |
| Windows Engineering Review | TBD | Pending | TBD |
| Linux Engineering Review | TBD | Pending | TBD |
| Android Engineering Review | TBD | Pending | TBD |
| macOS Engineering Review | TBD | Pending | TBD |
| Legal / License Review | TBD | Pending | TBD |
