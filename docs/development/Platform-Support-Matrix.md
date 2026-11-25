# GRID File Manager — Platform Support Matrix

**Dokumen:** `Platform-Support-Matrix.md`  
**Produk:** GRID File Manager  
**Versi:** 1.0  
**Status:** Proposed baseline — versi OS minimum menunggu hasil PoC  
**Tanggal:** 14 November 2026  
**Dokumen terkait:** MVP Scope, SRS, Technical Architecture, Security Architecture, Development Roadmap, Testing Strategy.

---

## 1. Tujuan

Dokumen ini menetapkan kebijakan dukungan platform GRID File Manager agar:
- tim tidak menjanjikan kemampuan identik pada OS yang memiliki model permission berbeda;
- pengembangan dapat diuji secara terukur;
- minimum OS/API version ditetapkan berdasarkan bukti kompatibilitas;
- fitur dapat diaktifkan/nonaktifkan berdasarkan capability provider;
- rilis dan known limitations dapat dikomunikasikan dengan jelas.

**Penting:** nama stack dan arah integrasi di bawah adalah keputusan arsitektur yang diusulkan. Minimum OS versions belum dibekukan. Jangan mengarang angka minimum sebelum build, permission, packaging, lifecycle, dan security PoC diselesaikan.

## 2. Platform yang menjadi target produk

| Platform | Status produk | UI/application stack | Shared Core integration | Native package direction |
|---|---|---|---|---|
| Windows desktop | Target utama | C# / WinUI 3 | Versioned C ABI, P/Invoke | MSIX sebagai kandidat utama; MSI/EXE dipertimbangkan |
| Linux desktop | Target utama | Rust / GTK4 / Libadwaita | Direct Rust crates | Flatpak; DEB/RPM dipertimbangkan |
| Android | Target produk | Kotlin / Jetpack Compose | JNI | AAB untuk Play Store; APK untuk distribusi langsung |
| macOS desktop | Target utama | SwiftUI + AppKit | C ABI / Swift-compatible bridge | Signed & notarized DMG/PKG; App Store dipertimbangkan terpisah |

Tidak ada satu framework UI lintas platform yang dipaksakan. Domain logic bersama tidak berarti UI dan permission model harus disamakan.

## 3. OS minimum dan support tiers

### 3.1 Kebijakan penetapan versi

Minimum OS/API version setiap platform harus ditetapkan setelah:
1. toolchain dan SDK tersedia pada CI;
2. Rust Shared Core dapat dipanggil dengan aman;
3. permission/provider APIs yang dibutuhkan tersedia;
4. packaging/signing dapat dibangun dan diuji;
5. security update policy dan lifecycle OS diperiksa;
6. perangkat/OS minimum dan versi terbaru lulus smoke/regression test.

Untuk saat ini, nilai di bawah tetap `TBD`:

| Platform | Minimum supported version | Recommended version | Minimum hardware | Decision gate |
|---|---|---|---|---|
| Windows | TBD setelah PoC WinUI 3/SDK | Versi Windows yang masih mendapat security servicing dan didukung toolchain | TBD | Windows build, ACL, file locks, shell, installer, FFI |
| Linux | TBD; distro/package baseline harus disebut eksplisit | Distro LTS terbaru yang masuk daftar support | TBD | GTK4/Libadwaita, GLib/GIO, portals, packaging, filesystem |
| Android | TBD API level | Versi Android yang masih didukung dan umum pada target pengguna | TBD | SAF grants, JNI, Keystore, WorkManager, Play policy |
| macOS | TBD deployment target | Versi macOS yang masih menerima security updates | TBD | Swift toolchain, sandbox, bookmarks, Keychain, signing/notarization |

Jangan menulis “mendukung semua versi Windows/Linux/Android/macOS”. Rilis harus menyebutkan versi yang benar-benar telah diuji.

### 3.2 Support tiers

| Tier | Makna | Komitmen |
|---|---|---|
| Tier 1 — Supported | OS/package/version berada di matriks rilis resmi | Build, smoke test, regression suite, security checks, dan bug triage |
| Tier 2 — Compatible / Best effort | Dapat berjalan tetapi belum mendapat keseluruhan matriks test | Tidak dijamin setara; known limitations harus dipublikasikan |
| Tier 3 — Experimental | Digunakan untuk eksplorasi/PoC | Tidak ada jaminan stabilitas atau migrasi data; jangan digunakan sebagai satu-satunya lokasi data penting |

Hanya Tier 1 yang boleh disebut “officially supported”.

## 4. Capability matrix

Legenda:
- **MVP:** target kemampuan MVP.
- **Adapted:** tersedia dengan UX atau batasan khusus platform.
- **Conditional:** tergantung provider/permission/OS.
- **Later:** bukan scope MVP.
- **N/A:** tidak sesuai dengan model platform.

| Capability | Windows | Linux | Android | macOS |
|---|---|---|---|---|
| Native file navigation | MVP | MVP | MVP, SAF-centric | MVP |
| Local file inspector | MVP | MVP | Adapted / provider metadata | MVP |
| Create/copy/move/rename | Conditional | Conditional | Conditional, SAF/provider-specific | Conditional |
| Trash/recycle behavior | Conditional | Conditional | Conditional / provider-specific | Conditional |
| Multi-select | MVP | MVP | Adapted | MVP |
| Tabs | MVP | MVP | N/A untuk MVP UX | MVP |
| Dual-pane | MVP | MVP | Later / N/A | MVP |
| Batch operation | MVP | MVP | Adapted, user-visible operation | MVP |
| Operation progress | MVP | MVP | Adapted to lifecycle/foreground limits | MVP |
| Cancellation | Conditional | Conditional | Conditional | Conditional |
| SHA-256 | MVP | MVP | MVP with lifecycle constraints | MVP |
| Text/code/Markdown preview | MVP | MVP | MVP | MVP |
| ZIP listing/extraction | MVP, sandbox/temp safe | MVP, sandbox/temp safe | Conditional on URI/provider | MVP |
| Local SQLite metadata | MVP | MVP | MVP | MVP |
| Selected-location indexing | MVP | MVP | Conditional on persisted URI grants and background policy | MVP |
| Filename search | MVP | MVP | MVP within granted scope | MVP |
| Exact duplicate detection | MVP | MVP | Conditional scope/storage access | MVP |
| Large-file overview | MVP | MVP | Conditional; scoped locations only | MVP |
| User tags | MVP | MVP | MVP | MVP |
| Project Bundles/workspaces | MVP | MVP | Adapted | MVP |
| Encrypted Vault | Later | Later | Later | Later |
| Automation engine | Later | Later | Later / OS-limited | Later |
| P2P transfer | Later | Later | Later / background and network constraints | Later |
| Cloud sync | Later, optional service | Later, optional service | Later, optional service | Later, optional service |
| Clipboard bridge | Later / restricted | Later / desktop-environment-dependent | Restricted by Android policy | Later / permission and UX-dependent |
| Advanced PDF/Office preview | Later | Later | Later | Later |
| Plugins/extensions | Later | Later | Later | Later |

Capability matrix tidak menyatakan bahwa semua aksi file didukung oleh semua filesystem. Runtime capability discovery harus menentukan fitur yang dapat dieksekusi pada lokasi terpilih.

## 5. Platform behavior and implementation notes

### 5.1 Windows

**Stack:** C# / WinUI 3, Windows SDK, Win32/Windows Storage APIs, Rust C ABI.

Perhatian:
- Hormati NTFS/ReFS/removable/network filesystem behavior sesuai API yang digunakan.
- Hormati ACL, file locks, Controlled Folder Access, antivirus scanning, dan UAC.
- Jangan menganggap operasi rename/move selalu dapat dilakukan saat file sedang dipakai aplikasi lain.
- File identity dapat memanfaatkan identifier OS bila tersedia, tetapi tetap harus memiliki fallback provider-aware.
- Integrasi Recycle Bin harus menggunakan mekanisme OS yang sesuai; jangan mengklaim seluruh provider mendukung restore.
- Installer/update/signing harus diuji pada clean machine, bukan hanya developer workstation.
- P/Invoke wajib menggunakan ownership dan error mapping yang terdokumentasi.

**PoC wajib:** C# memanggil Rust C ABI, streaming hash, copy dengan progress/cancellation, permission denied, file lock, dan crash-safe shutdown.

### 5.2 Linux

**Stack:** Rust / GTK4 / Libadwaita, GIO/GLib, D-Bus, Rust Shared Core.

Perhatian:
- Tentukan distro/package baseline dan versi library minimum.
- Uji GNOME dan KDE; tidak semua behavior portal, file chooser, notification, theme, dan desktop integration sama.
- GIO URI/provider dapat mewakili lokasi yang bukan POSIX path biasa; jangan memaksakan semua item ke `PathBuf`.
- Flatpak sandbox/portal behavior harus diuji terpisah dari native DEB/RPM.
- Periksa filesystem case sensitivity, permissions, symlink, mount/removable media, dan watcher limits.
- Filesystem watcher dapat kehilangan atau menggabungkan event; reconciliation wajib.
- Jangan mengasumsikan inotify memberi histori lengkap.

**PoC wajib:** file picker/portal, GIO URI, watcher/reconciliation, SQLite, package build, dan akses folder yang tidak diberi izin.

### 5.3 Android

**Stack:** Kotlin / Jetpack Compose, Storage Access Framework (SAF), MediaStore bila sesuai, WorkManager, Android Keystore, Rust JNI.

Perhatian:
- SAF URI dan persisted URI permission menjadi model akses utama untuk dokumen/folder yang dipilih user.
- Jangan menganggap akses root atau akses penuh ke shared storage tersedia.
- Provider dapat membatasi rename, move, delete, metadata, random access, atau operasi batch.
- URI dapat menjadi tidak valid ketika grant dicabut, media dilepas, atau dokumen dipindah/dihapus.
- Operasi panjang harus mengikuti lifecycle dan background-execution rules. WorkManager cocok untuk pekerjaan deferrable, bukan jaminan eksekusi tepat waktu.
- Untuk pekerjaan yang harus tampak aktif, evaluasi foreground execution sesuai platform policy.
- Jangan menjanjikan proses berlanjut tanpa henti setelah app ditutup atau sistem membatasi background task.
- Tidak ada dual-pane desktop yang dipaksakan; gunakan navigation stack, selection mode, contextual action, dan Android sharesheet bila sesuai.
- Android Keystore melindungi key material; jangan mengekspor kunci mentah ke log atau database biasa.
- File preview harus tetap aman terhadap intent/provider yang tidak tepercaya.

**PoC wajib:** JNI lifecycle/threading, SAF folder grant, persisted permission/revocation, provider dengan capability berbeda, Keystore, foreground/background operation, process death, dan resume/reconciliation.

### 5.4 macOS

**Stack:** SwiftUI + AppKit, FileManager, security-scoped bookmarks, Keychain, FSEvents, Rust C ABI.

Perhatian:
- App sandbox dan user-granted file access membatasi ruang operasi.
- Security-scoped bookmarks harus di-resolve, diakses, dan dilepas sesuai lifecycle; bookmark dapat stale.
- FSEvents merupakan mekanisme observasi, bukan histori yang lengkap; lakukan reconciliation.
- Gunakan Keychain untuk credential/key protection.
- Signing, hardened runtime, entitlements, dan notarization harus masuk CI/release checklist.
- Integrasi Trash dan metadata harus memakai API yang sesuai sandbox.
- C ABI harus memiliki ownership contract yang jelas untuk Swift concurrency.

**PoC wajib:** security-scoped bookmarks, sandbox file access, stale bookmark recovery, FSEvents reconciliation, Keychain, C ABI, signing, dan notarization.

## 6. Shared Core compatibility contract

Shared Core tidak boleh mengasumsikan perilaku OS yang seragam. Setiap operasi provider harus mengembalikan capabilities, misalnya:

```text
ProviderCapabilities
  can_list
  can_read
  can_write
  can_create
  can_copy
  can_move
  can_rename
  can_trash
  can_permanently_delete
  can_stream_read
  can_seek
  can_watch_changes
  can_persist_reference
  max_supported_batch_size (optional)
```

Daftar di atas bersifat ilustratif; nama dan tipe final ditentukan di contract/ADR.

Aturan:
- `false` atau `unknown` tidak boleh diperlakukan sebagai `true`.
- Capability dapat berubah setelah permission dicabut atau provider menjadi offline.
- Error dari OS/provider harus dipetakan menjadi error model yang stabil tanpa kehilangan detail diagnostik.
- Platform adapter harus menguji race condition: capability diketahui mendukung, lalu permission berubah sebelum operasi.

## 7. Test matrix per platform

### 7.1 Minimum device/OS matrix

Setiap platform Tier 1 harus diuji pada:
- minimum supported OS/version;
- current supported OS/version;
- satu konfigurasi hardware rendah yang masih masuk target;
- satu konfigurasi hardware umum;
- environment dengan permission dibatasi;
- environment dengan storage/provider yang berbeda bila relevan.

Jumlah device final tergantung anggaran QA, tetapi satu emulator/simulator saja tidak cukup untuk menyimpulkan seluruh behavior filesystem.

### 7.2 Required test scenarios

| Scenario | Windows | Linux | Android | macOS |
|---|---:|---:|---:|---:|
| Permission allowed/denied | Required | Required | Required | Required |
| Permission revoked mid-session | Required | Required | Required | Required |
| File/folder renamed externally | Required | Required | Required | Required |
| File deleted externally | Required | Required | Required | Required |
| File locked/in use | Required | Required | Provider-dependent | Required |
| Disk full / low storage | Required | Required | Required | Required |
| Removable media removed | Required | Required | Required | Required |
| Network/provider offline | Required | Required | Provider-dependent | Required |
| Unicode and unusual names | Required | Required | Required | Required |
| Case sensitivity behavior | Required | Required | Provider-dependent | Required |
| Symlink/reparse-point behavior | Required | Required | N/A/provider-specific | Required |
| Large file streaming | Required | Required | Required where supported | Required |
| Large directory listing | Required | Required | Required | Required |
| App crash/restart reconciliation | Required | Required | Required | Required |
| Archive traversal/bomb fixtures | Required | Required | Required | Required |
| FFI/JNI ownership and lifecycle | P/Invoke | Direct Rust | JNI | C ABI |

### 7.3 Linux distribution matrix

Linux support must name the actual distributions and packaging formats tested. Suggested validation plan:
- one GNOME-oriented LTS distribution;
- one KDE-oriented distribution;
- Flatpak sandboxed environment;
- one native package environment (DEB or RPM) if distributed.

Do not promise compatibility with every distribution simply because the application compiles against GTK4.

## 8. Release readiness per platform

| Gate | Evidence required |
|---|---|
| Build | Reproducible CI build for declared target/version |
| Integration | Native UI ↔ Rust Core bridge tests |
| Permissions | Allowed, denied, revoked, and re-granted states tested |
| Filesystem | Copy/move/rename/delete and conflict handling tested on target FS |
| Reliability | Crash/restart, partial operations, index reconcile tested |
| Security | Static analysis, dependency scanning, secret scanning, archive/path tests |
| UX/accessibility | Keyboard/screen reader/contrast/scaling smoke tests as relevant |
| Packaging | Install, upgrade, uninstall, clean install, and rollback tested |
| Signing | Platform signing/notarization policy satisfied where applicable |
| Documentation | Supported versions, known limitations, and package formats published |

A platform release can be delayed independently. One platform failing a release gate must not force the team to make unsupported claims for that platform.

## 9. Build and packaging policy

| Platform | Development artifact | Beta artifact | Public artifact |
|---|---|---|---|
| Windows | Local dev build | Signed internal/closed build | Signed MSIX/MSI/EXE according to channel |
| Linux | Dev package/build | Flatpak or native package in test repo | Explicitly supported Flatpak/DEB/RPM formats |
| Android | Debug APK | Signed internal/closed testing AAB/APK | Signed AAB for store; APK only for defined distribution channel |
| macOS | Local app build | Signed test DMG | Signed and notarized DMG/PKG or approved store package |

Do not share unsigned release binaries as trusted production artifacts. Keep signing material outside repository and CI logs.

## 10. Version support and deprecation policy

- Publish minimum OS/API versions and tested versions in every release.
- Recheck upstream OS support and SDK/toolchain compatibility before changing the minimum.
- Announce deprecation before removing a Tier 1 OS version, subject to security urgency.
- Do not silently drop access to local user data when OS support changes.
- Database migrations must preserve user metadata or provide an explicit export/backup path.
- Keep local file contents untouched during app uninstall unless user explicitly chooses a separate cleanup action.

## 11. Open decisions

| Decision | Owner | Required evidence | Status |
|---|---|---|---|
| Windows minimum version | Product + Windows engineering | WinUI/SDK compatibility, OS lifecycle, filesystem tests | Open |
| Linux distro and package list | Product + Linux engineering | GTK/GIO baseline, portal behavior, QA capacity | Open |
| Android minimum API level | Product + Android engineering | SAF, Compose/toolchain, target device data, Play policy | Open |
| macOS minimum version | Product + macOS engineering | Swift/toolchain, sandbox, notarization support | Open |
| Supported filesystems | Engineering + QA | Tested behavior and known limitations | Open |
| Simultaneous versus staged GA | Product Owner | Platform PoC status, team capacity, quality evidence | Open |
| Package signing/distribution | Release owner | Store/channel requirements and key management | Open |

## 12. Policy statement

GRID File Manager is cross-platform by product intent, but **support is earned per platform and release**. A shared codebase or successful compilation is not sufficient evidence of full platform support. The published matrix must always reflect builds, permissions, filesystem behavior, security tests, and user workflows that were actually validated.
