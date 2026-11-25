# Milestone 002: Windows Filesystem Provider Design

| Field | Value |
|---|---|
| Status | Decisions approved; native Windows behaviour **unverified** |
| Scope | Read-only directory browsing. No UI, FFI, database or write operations |
| Related | ADR-0002, ADR-0005 and ADR-0006 (all `Proposed`; unchanged) |

## 1. Approved decisions

1. Generic `Entry<N>` and `Metadata<N>`; platform metadata only in `native`; `Symlink` renamed to
   `Link`; `Locked` and `Unavailable` error categories added. No provider trait and no
   `grid-domain` crate.
2. A physical Windows 11 Pro machine is authoritative for native testing. Until then, Ubuntu tests
   the platform-independent logic and cross-compilation checks types only. No paid CI and no
   external push.
3. Cloud directories are opened in two steps. Name surrogates are never followed, identity is
   verified, unverifiable cases fail closed, and unknown tags are handled conservatively.

## 2. Shared contract

`EntryKind`, `Entry<N>`, `Metadata<N> { size, modified, native }` and `Error` live in
`grid-fs/src/lib.rs`. `size: None` means unknown. Each provider exposes `Directory::open`,
`open_child` and `entries`; this is a naming convention, not a trait.

## 3. Windows provider

| Concern | Approach |
|---|---|
| Open scope | `std` `OpenOptions` with backup semantics and open-reparse-point |
| Open child | `NtCreateFile` relative to the parent handle, open-reparse-point |
| Classification | Attributes and tag are read from the opened handle |
| Enumeration | `FileIdExtdDirectoryInfo` on a freshly reopened handle |
| End of listing | Delete-pending or zero link count yields `Err(NotFound)` |
| Names | UTF-16, lossless through `OsString` |
| Child names | Empty, `.`, `..`, `\`, `/`, `:`, NUL and over-long names are rejected |

Dependency: `windows-sys` (Windows targets only), thin bindings already present in `Cargo.lock`.
`unsafe` is confined to `windows.rs`. Record parsing and policy are safe code in `win32.rs`, which
is also tested on Linux.

## 4. Reparse point policy

| Tag | Listed as | Opening as a directory |
|---|---|---|
| Name-surrogate bit set (symlink, junction, mount point, others) | `Link` | `Error::Link` |
| Cloud family `0x9000001A` to `0x9000F01A` | `File` or `Directory` | Two-step |
| Any other tag | `File` or `Directory` | Refused: `Error::Io` of kind `Unsupported` |

Two-step cloud open:

1. Open the reparse point itself and read its tag.
2. Record volume and file identity. If unavailable or a placeholder value, fail.
3. Reopen **the held handle** (`ReOpenFile`) without open-reparse-point. No name is looked up again,
   so an entry swapped by name cannot redirect the reopen. This refines the earlier proposal, which
   reopened by name.
4. Require the same volume and file identity and a non-surrogate tag. Otherwise fail.

Listing a verified directory reopens its handle the same way and repeats the checks.

## 5. Deferred

- Fallback for filesystems that reject `FileIdExtdDirectoryInfo`. Listing fails with an error there.
  Add it only if testing on the Windows machine shows it is needed.
- Following a link on explicit user request.
- Owner, ACL and link-count metadata.

## 6. Limitations

This is not a sandbox. A held handle follows a moved directory. Links earlier in the path given to
`open` are followed. Access is checked at open time. Enumerated metadata is a snapshot. Calls block.
Open handles may prevent renaming parent folders.

Residual race: if the held cloud directory itself were converted into a name surrogate between
reading its tag and reopening it, the reopen might follow it before the identity check rejects the
result.

## 7. Verification required on Windows 11

Run on the Windows machine from the repository root:

```text
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
```

Run `cargo test` once as a standard user, and once with Developer Mode enabled so that the symbolic
link test is not skipped.

None of the following is established by Ubuntu tests or cross-compilation:

- every `tests/windows_browsing.rs` case;
- `ReOpenFile` on directory handles;
- end-of-listing and removed-directory behaviour, including empty volume roots;
- link count of live directories (a zero would be reported as removed);
- case-sensitive directories, reserved device names and trailing dots;
- ACL denial, sharing violations and long paths;
- OneDrive folders: whether they expose a reparse tag, list completely and use the network.
  **OneDrive compatibility is not claimed**;
- FAT or exFAT, SMB, removable-drive removal and mounted volumes.
