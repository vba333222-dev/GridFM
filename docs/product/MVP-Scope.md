# GRID File Manager — MVP Scope

**Dokumen:** `MVP-Scope.md`  
**Produk:** GRID File Manager  
**Versi:** 1.0  
**Status:** Proposed baseline — perlu persetujuan Product Owner sebelum dianggap frozen  
**Tanggal:** 14 November 2026  
**Dokumen terkait:** Product Blueprint v1.2, Technical Architecture v1.0, SRS v1.0, Database Design, Security Architecture, Development Roadmap, Testing Strategy, Design System.

---

## 1. Tujuan dokumen

Dokumen ini mengubah prioritas P0 dalam SRS menjadi batas rilis yang dapat dikerjakan, diuji, dan diterima. Tujuannya bukan menambahkan fitur baru, melainkan mencegah MVP berkembang tanpa kendali (*scope creep*).

MVP GRID File Manager harus membuktikan tiga hal:

1. Pengguna dapat mengelola file lokal dengan aman melalui pengalaman native yang konsisten dengan OS.
2. Pengguna dapat menemukan, memeriksa, dan mengelompokkan file tanpa harus memindahkan file ke dalam sistem GRID.
3. Data organisasi GRID (tag, workspace, operation journal, dan indeks) tetap lokal, dapat dibangun ulang bila perlu, dan tidak mengunci file asli.

MVP **tidak** bergantung pada akun, koneksi internet, GRID Private Cloud, atau layanan AI.

## 2. Definisi dan prinsip scope

- **MVP 0.1 — Core File Management:** fondasi file manager lokal yang benar-benar dapat digunakan.
- **MVP 0.2 — File Intelligence:** indeks lokal, pencarian, hash, duplikat persis, dan wawasan penyimpanan.
- **MVP 0.3 — Organization:** tag dan Project Bundles/workspaces.
- **MVP 1.0:** gabungan 0.1, 0.2, dan 0.3 setelah seluruh release gate terpenuhi.

Ketiga increment tersebut adalah urutan pengiriman yang disarankan, bukan janji tanggal. Tim dapat menjalankannya lebih bertahap sesuai kapasitas.

### 2.1 Prinsip wajib

1. **Local-first:** fungsi inti berjalan tanpa login dan internet.
2. **Native UI:** antarmuka mengikuti konvensi OS; domain logic dapat digunakan bersama melalui Rust Shared Core.
3. **Explicit scope:** pengguna memilih lokasi yang ingin diakses atau diindeks.
4. **Source of truth:** filesystem/provider tetap menjadi sumber kebenaran; indeks lokal hanya cache yang dapat direkonsiliasi dan dibangun ulang.
5. **Non-destructive by default:** tidak ada overwrite, pemindahan massal, atau penghapusan diam-diam.
6. **Capability-aware:** tombol dan tindakan mengikuti izin, provider, filesystem, dan kemampuan OS.
7. **No AI in MVP:** tidak ada LLM, embedding, AI API, cloud inference, semantic search, atau model lokal.
8. **No cloud dependency:** tidak ada fitur local MVP yang gagal hanya karena layanan GRID Private Cloud tidak tersedia.

## 3. Target pengguna dan pekerjaan utama

| Pengguna | Pekerjaan utama yang harus dapat diselesaikan |
|---|---|
| Individual / professional | Menjelajahi folder, memindahkan dan menyalin file, memeriksa detail, mencari file, menemukan duplikat, dan mengelola proyek |
| Developer / technical user | Menavigasi banyak folder, mengelola file sumber, memeriksa hash, mencari nama file, dan mengelompokkan aset kerja |
| Content / creative user | Mengelola kumpulan aset, memeriksa metadata dasar, dan mengumpulkan referensi file dalam workspace |
| Power user | Mengoperasikan dua lokasi desktop, menjalankan batch operation dengan preview, dan meninjau operation journal |

MVP tidak ditargetkan menjadi pengganti lengkap aplikasi khusus seperti DAM, DMS, backup suite, cloud-drive, atau aplikasi editing profesional.

## 4. In-scope

### 4.1 MVP 0.1 — Core File Management

| Area | Fitur yang termasuk | Batasan / acceptance ringkas |
|---|---|---|
| App shell | Shell native, navigasi lokasi, breadcrumb/location context, panel file | Status loading, empty, permission denied, inaccessible, dan error tersedia |
| File listing | Daftar file/folder dengan nama, tipe, ukuran, waktu yang tersedia | Tidak mengklaim metadata yang tidak disediakan provider |
| Navigation | Masuk folder, kembali/maju, buka file melalui aplikasi terkait | Hanya lokasi yang diizinkan OS/provider |
| Desktop productivity | Tab dan dual-pane | Hanya untuk Windows/Linux/macOS; implementasi mengikuti UX native |
| Selection | Single/multi-select, select all, contextual actions | Aksi hanya ditampilkan bila didukung |
| File operations | Create folder, open, copy, move, rename, delete-to-trash/quarantine jika tersedia | Tidak ada silent overwrite; konflik harus dikonfirmasi |
| Batch operations | Copy/move/delete dalam batch dasar | Preview dampak, progress, cancellation jika memungkinkan, hasil per item; batch rename ditunda sesuai prioritas SRS P1 |
| Conflict handling | Skip, replace setelah konfirmasi, keep both, review | Kebijakan diterapkan eksplisit; tidak ada default replace tersembunyi |
| Operation journal | Catatan operasi GRID dan hasilnya | Bukan audit histori seluruh filesystem; tidak menyimpan isi file |
| File inspector | Nama, tipe, ukuran, timestamps, lokasi, provider, metadata yang tersedia | Timestamp filesystem dibedakan dari waktu event GRID |
| Hashing | SHA-256 sesuai permintaan pengguna | Streaming/bounded memory; hasil menampilkan status, ukuran, dan algoritma |
| Preview | Text, code, Markdown dalam mode aman | Tidak mengeksekusi script, macro, atau embedded active content |
| Archive | Listing ZIP dan extraction yang didukung | Validasi path traversal, batas ukuran/ekspansi, dan konflik tujuan |
| Settings | Preferensi dasar, lokasi database/cache, indexing controls saat 0.2 tersedia | Tidak menyimpan credential/key dalam plaintext settings |

**Catatan delete:** operasi delete harus menggunakan trash/recycle bin atau mekanisme quarantine bila provider memungkinkan. Permanent delete harus menjadi tindakan terpisah dengan peringatan dan konfirmasi. GRID tidak boleh menjanjikan pemulihan universal.

### 4.2 MVP 0.2 — File Intelligence

| Area | Fitur yang termasuk | Batasan / acceptance ringkas |
|---|---|---|
| Local index | Indeks metadata untuk lokasi yang dipilih pengguna | Dapat pause, exclude, rebuild, dan reconcile |
| Filename search | Pencarian nama file/folder pada lokasi terindeks dan yang dapat diakses | Menyebutkan scope dan lokasi hasil |
| Metadata filters | Filter tipe/extension, ukuran, tanggal, lokasi | Hanya menggunakan metadata yang tersedia |
| Exact duplicates | Identifikasi melalui ukuran dan SHA-256 terverifikasi | Kandidat tidak otomatis dihapus atau digabung |
| Large files | Daftar file besar pada scope scan | Menampilkan cakupan dan waktu scan |
| Storage overview | Ringkasan pemakaian pada lokasi yang dipilih | Tidak menampilkan hasil seolah mencakup seluruh disk jika akses terbatas |
| Index reconciliation | Memperbaiki index dari perubahan filesystem yang terlewat | Event watcher bukan satu-satunya sumber kebenaran |
| Resource controls | Pause, exclude folder, batas concurrency/resource yang wajar | Indexing tidak boleh membuat UI tidak responsif |

**Batasan indeks:** MVP mengindeks metadata yang diperlukan, bukan isi dokumen secara menyeluruh. Content indexing/OCR ditunda.

**Batasan duplikat:** dua file hanya boleh diberi label “exact duplicate” setelah hash kontennya sama dan pemeriksaan ukuran konsisten. File yang sekadar memiliki nama sama tidak boleh dianggap duplikat.

### 4.3 MVP 0.3 — Organization

| Area | Fitur yang termasuk | Batasan / acceptance ringkas |
|---|---|---|
| Tags | Buat, ubah nama, hapus, dan pasang tag pada file/folder yang direferensikan | Tag disimpan sebagai metadata GRID lokal |
| Tag filters | Filter berdasarkan satu atau beberapa tag | Hanya pada item yang dapat diakses/terindeks |
| Workspaces | Buat, rename, buka, dan hapus workspace | Menghapus workspace tidak menghapus file sumber |
| Project Bundles | Tambah/hapus referensi file/folder ke workspace | Secara default reference-only; tidak memindahkan atau menyalin file |
| Broken references | Tandai missing, moved, offline, inaccessible, atau permission denied | Pengguna dapat mencoba relink secara eksplisit |
| Workspace context | Tampilan kumpulan item workspace | Notes/checklists belum termasuk MVP; P1 |

**Aturan Project Bundle:** workspace menyimpan referensi provider-aware. Path saja tidak dianggap identitas permanen. Relink tidak boleh mengubah sumber file tanpa persetujuan pengguna.

## 5. Di luar scope MVP

Fitur berikut tidak boleh dimasukkan ke MVP tanpa perubahan scope yang disetujui:

- GRID Private Cloud, akun, login, sinkronisasi remote, cloud storage, dan remote share.
- AI assistant, AI search, embeddings, semantic duplicate detection, cloud inference, atau local AI model.
- Batch rename dan smart file naming (SRS P1).
- Automation engine, visual workflow builder, folder rules, dan scheduled file expiration.
- Visual near-duplicate detection.
- Encrypted Vault.
- Metadata sanitization dan destructive metadata editing.
- PDF/Office preview tingkat lanjut, annotation, OCR, dan signature workflow.
- RAW/professional image pipeline, PSD/AI/Sketch/Figma/3D preview.
- Parquet/data profiling dan advanced CSV viewer.
- P2P device transfer, remote relay, clipboard bridge, dan shared dropzone.
- SMB/SFTP/WebDAV dan cloud provider connectors.
- Plugin/extension ecosystem.
- Universal backup, universal undelete, universal secure erase, atau universal dependency detection.
- Workspace collaboration/comments dan multi-user sharing.

Fitur-fitur tersebut tetap berada di roadmap P1/P2/P3, bukan dihapus dari visi produk.

## 6. Persyaratan lintas platform untuk MVP

| Area | Windows | Linux | Android | macOS |
|---|---|---|---|---|
| Native shell | WinUI 3 / C# | GTK4 / Libadwaita / Rust | Kotlin / Jetpack Compose | SwiftUI + AppKit |
| Browse local | Lokasi yang dapat diakses user | Lokasi yang dapat diakses user; GIO untuk provider yang didukung | SAF URI dan lokasi yang diizinkan | Security-scoped access/bookmarks |
| Copy/move | Windows filesystem APIs; hormati ACL/locks | Rust core + GIO/native adapter sesuai provider | SAF/provider capabilities; operasi dapat dibatasi provider | FileManager/security-scoped access |
| Delete | Recycle Bin bila integrasi mendukung; fallback dijelaskan | Trash/GIO jika didukung; fallback dijelaskan | Provider delete/trash behavior dapat berbeda | Trash melalui API yang didukung |
| Tabs / dual-pane | Ya | Ya | Tidak dipaksakan; gunakan navigation stack dan selection mode | Ya, mengikuti pola native |
| Indexing | Hanya scope yang dipilih | Hanya scope yang dipilih | Hanya URI/folder grant yang masih valid; background terbatas | Hanya scope yang diizinkan |
| SHA-256 | Local streaming | Local streaming | Foreground/progress-aware; background sesuai batas OS | Local streaming |
| Workspaces/tags | Local SQLite | Local SQLite | Local SQLite | Local SQLite |
| Cloud | Tidak pada MVP | Tidak pada MVP | Tidak pada MVP | Tidak pada MVP |

Kemampuan yang tidak tersedia pada suatu provider harus dijelaskan dalam UI. Jangan menyamarkan keterbatasan provider sebagai bug yang bisa diatasi dengan permission bypass.

## 7. Non-functional baseline untuk MVP

Angka target final perlu dikonfirmasi melalui PoC dan pengukuran perangkat nyata. Sebelum itu, gunakan prinsip penerimaan berikut:

### 7.1 Responsiveness dan resource use

- Navigasi folder kecil tidak boleh menunggu indexing selesai.
- File hashing/copy besar harus menggunakan streaming dan tidak memuat seluruh file ke RAM.
- UI tetap dapat menerima input saat operasi berjalan.
- Progress menampilkan jumlah item selesai/total bila dapat dihitung; jika tidak, gunakan status indeterminate.
- Batch operation harus memiliki cancellation semantics yang dijelaskan.
- Indexing memiliki pause dan exclude controls.
- Large folder listing diuji menggunakan dataset sintetis dan realistis.

### 7.2 Data integrity

- Setiap file operation memvalidasi permission dan identitas item sebelum tindakan destruktif.
- Copy/move yang gagal sebagian melaporkan item yang sukses, gagal, dilewati, dan belum selesai.
- Tidak boleh melaporkan operasi sukses bila hasil belum diverifikasi sesuai metode yang dipilih.
- SQLite menggunakan migration, transaction, foreign key enforcement, dan integrity check yang sesuai.
- Index dapat direbuild tanpa mengubah file asli.
- Crash/restart tidak boleh menyebabkan operation journal mengklaim operasi yang belum selesai sebagai berhasil.

### 7.3 Privacy dan security

- Tidak ada upload otomatis pada MVP.
- Tidak ada telemetry berisi nama/path file atau konten file secara default.
- Lokasi index/cache/database didokumentasikan.
- File preview tidak mengeksekusi konten aktif.
- Archive extraction mencegah path traversal dan membatasi resource consumption.
- Error/log tidak mengeluarkan isi file, credential, token, atau material rahasia.
- Dependency dan license review dilakukan sebelum library dimasukkan.

### 7.4 Accessibility dan UX

- Core desktop workflows dapat digunakan dengan keyboard.
- Fokus, selection, dialog, progress, dan error memiliki state yang jelas.
- Kontras, skala teks, reduced motion, dan screen reader diperiksa per platform.
- Warna brand mengikuti `design-system.md`: Storm Grey, Matte Black, Safety Orange, dan pastel support palette; warna tidak menjadi satu-satunya pembeda status.

## 8. Definition of Done

Sebuah fitur MVP hanya dapat dinyatakan selesai jika:

1. Requirement SRS yang terkait telah dipetakan.
2. User flow, state loading/error/empty/permission, dan acceptance criteria tersedia.
3. Implementation sesuai batas arsitektur dan tidak menambahkan ketergantungan cloud tanpa keputusan.
4. Unit test dan component/integration test relevan lulus.
5. Platform test dijalankan pada platform yang dinyatakan supported.
6. File operation diuji pada success, permission denied, conflict, cancellation, partial failure, file changed, dan app restart bila relevan.
7. Security/privacy review dilakukan untuk akses file, parser, archive, logging, dan data lokal.
8. Accessibility smoke test dilakukan.
9. Dokumentasi, changelog, dan known limitations diperbarui.
10. Tidak ada blocker P0 atau data-loss bug terbuka.

## 9. Release gates

### Gate A — MVP 0.1

- Browse/open/inspect lokasi yang diizinkan berjalan di setiap platform target yang masuk rilis.
- Copy/move/rename/delete-to-trash memiliki hasil per item dan error yang jujur.
- Conflict handling tidak pernah melakukan silent overwrite.
- Operation journal akurat untuk operasi GRID.
- Text/code/Markdown preview tidak menjalankan konten aktif.
- ZIP listing/extraction lulus archive safety tests.
- PoC platform dan integrasi Rust Shared Core telah disetujui.

### Gate B — MVP 0.2

- Index dapat pause, exclude, rebuild, dan reconcile.
- Pencarian menghormati permission dan scope.
- Exact duplicate dibangun dari SHA-256 yang valid, bukan nama file.
- Tidak ada auto-delete duplikat.
- Large-file/storage summary selalu memperlihatkan cakupan scan.

### Gate C — MVP 0.3 / MVP 1.0

- Tag dan workspace tersimpan setelah restart.
- Penghapusan workspace tidak menghapus sumber file.
- Broken reference ditandai dengan benar dan relink eksplisit.
- Database migration/backup/recovery lokal diuji.
- Regression, accessibility, security, packaging, dan release documentation selesai.

## 10. Traceability awal ke SRS

| MVP capability | SRS requirement IDs |
|---|---|
| Native shell and navigation | FR-SHELL-001 … FR-SHELL-006 |
| File operations and safety | FR-FILE-001 … FR-FILE-009 |
| Inspector, metadata, SHA-256, tags | FR-INFO-001 … FR-INFO-004 |
| Search, index, duplicates, storage insight | FR-SEARCH-001 … FR-SEARCH-008 |
| Project Bundles/workspaces | FR-WS-001 … FR-WS-004 |
| Safe text/code/Markdown preview | FR-PREV-001 |
| Archive listing/extraction | FR-PREV-002 |

Pemetaan ini adalah baseline. Sebelum sprint planning, tim harus memeriksa kembali setiap requirement dan acceptance criteria di SRS, termasuk perubahan versi dokumen.

## 11. Keputusan yang masih harus disahkan

| Keputusan | Rekomendasi awal | Status |
|---|---|---|
| Platform pertama untuk engineering validation | Linux sebagai reference path, dengan PoC awal Windows/Android/macOS | Provisional |
| Platform pertama untuk public beta | Dipilih setelah hasil PoC dan target pengguna divalidasi | Open |
| Minimum OS/API versions | Tentukan berdasarkan PoC dan support policy | Open |
| MVP 1.0 simultaneous GA | Tidak diwajibkan; rollout bertahap diperbolehkan | Recommended |
| Archive formats | ZIP sebagai baseline awal; format lain harus melalui security/license review | Provisional |
| File indexing scope | Metadata only, user-selected locations | Recommended |
| Telemetry | Opt-in atau privacy-minimal; tidak memuat path/nama file | Open |
| Exact performance targets | Tetapkan setelah benchmark pada hardware baseline | Open |

## 12. Change control

Setiap penambahan fitur ke MVP harus menyertakan:
- alasan pengguna/bisnis;
- requirement baru atau perubahan requirement ID;
- dampak terhadap schedule/kapasitas;
- dampak pada Rust Shared Core dan setiap platform;
- dampak security/privacy/licensing;
- dampak database/migration;
- acceptance criteria dan test plan;
- persetujuan Product Owner.

Perubahan scope tidak boleh disisipkan hanya melalui instruksi coding agent atau pull request.
