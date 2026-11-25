# GRID File Manager — Product Blueprint

**Dokumen:** `blueprint.md`\
**Versi:** 1.2\
**Status:** Product planning baseline — rebranded v1.2\
**Nama:** GRID File Manager (codename; nama final menunggu pemeriksaan merek
dagang)\
**Kategori:** Universal File Management System\
**Pendekatan:** Native-first, offline-first, privacy-first\
**Model bisnis awal:** Freemium dan lisensi berbayar\
**Tanggal:** November 2026

------------------------------------------------------------------------

## 1. Tujuan Dokumen

Dokumen ini menjadi sumber kebenaran produk untuk perencanaan GRID File Manager dari
visi awal, ruang lingkup platform, katalog fitur, prioritas, pengalaman
pengguna, strategi rilis, hingga penambahan fitur di masa mendatang.

Dokumen ini **belum** menjadi spesifikasi implementasi teknis rinci.
Detail seperti kontrak FFI, struktur Rust workspace, skema database,
protokol IPC, threat model, dan token desain akan dibahas pada dokumen
terpisah:

-   `architecture.md` --- arsitektur software, komponen, integrasi
    native, data, keamanan, dan deployment.
-   `design-system.md` --- prinsip visual, token, komponen UI, pola
    interaksi, aksesibilitas, dan adaptasi native per platform.

Jika terjadi konflik, keputusan produk pada blueprint ini menentukan
*apa* yang harus dibangun; `architecture.md` menentukan *bagaimana*
sistem dibangun; `design-system.md` menentukan *bagaimana pengalaman dan
antarmuka disajikan*.

## 2. Ringkasan Produk

GRID File Manager adalah sistem pengelolaan file lintas platform yang menggabungkan
penjelajahan file, pencarian, pengelolaan siklus hidup, otomasi,
workspace berbasis konteks, analitik penyimpanan, keamanan, preview
berbagai format, dan konektivitas antarperangkat.

GRID File Manager bukan sekadar pengganti File Explorer atau Finder. Tujuannya adalah membantu pengguna mengelola **aset digital dan pekerjaan yang terkait dengannya**, tanpa memaksa pengguna memindahkan semua file ke satu lokasi.

GRID File Manager juga menyediakan **GRID Private Cloud**, yaitu layanan cloud resmi yang dioperasikan oleh GRID File Manager. Setiap pengguna atau organisasi memperoleh ruang penyimpanan privat masing-masing. Infrastruktur dapat dikelola oleh GRID File Manager, tetapi data dan hak akses setiap pelanggan harus terisolasi. Pelanggan A tidak boleh melihat, mencari, mengakses, atau mengetahui keberadaan file milik Pelanggan B.

### 2.1 Prinsip produk

1. **Native first** — setiap platform menggunakan bahasa, UI framework, API, pola interaksi, installer, dan integrasi sistem yang sesuai.
2. **Offline first** — fungsi inti pengelolaan file lokal tetap dapat digunakan tanpa internet. Fitur cloud dan sinkronisasi membutuhkan koneksi.
3. **Privacy first** — file lokal tidak diunggah secara diam-diam. Pengguna memilih file/folder yang diunggah atau disinkronkan. Data cloud setiap pelanggan wajib terisolasi.
4. **User control** — tindakan destruktif, otomasi, sinkronisasi, dan berbagi harus transparan serta dapat dikendalikan.
5. **Safe by default** — preview, pemrosesan, dan perubahan file mengutamakan salinan, preview dampak, validasi, serta mekanisme pemulihan yang realistis.
6. **Modular** — format, decoder, integrasi, konektor storage, dan kemampuan lanjutan dapat dikembangkan sebagai modul atau ekstensi.
7. **Consistent capability, native experience** — fungsi inti konsisten, tetapi UI dan perilaku mengikuti kebiasaan OS.
8. **No AI dependency** — produk tahap awal tidak menggunakan AI, model machine learning berbayar, API AI, atau layanan inferensi. Fitur cerdas awal menggunakan algoritma deterministik dan pemrosesan lokal konvensional.

### 2.2 Non-goals tahap awal

GRID File Manager tahap awal tidak akan:

- Menjadikan cloud wajib untuk menjalankan fungsi file lokal.
- Menggabungkan data pelanggan berbeda ke dalam ruang penyimpanan atau indeks yang dapat saling diakses.
- Membutuhkan akun untuk fungsi inti lokal; akun hanya diperlukan untuk layanan online seperti GRID Private Cloud.
- Mengunggah indeks atau isi file lokal ke server tanpa tindakan/fitur yang secara eksplisit diaktifkan pengguna.
- Menjalankan AI, semantic embedding, LLM, atau layanan AI eksternal.
- Menjadi editor penuh pengganti Photoshop, Office, CAD, IDE, atau video editor.
- Menjamin pemulihan file yang telah dihapus permanen tanpa backup atau snapshot.
- Menjamin deteksi seluruh dependency file pada semua aplikasi.
- Menjanjikan P2P internet langsung tanpa kemungkinan relay atau layanan rendezvous.
- Menyamakan seluruh kemampuan platform jika API atau izin OS tidak memungkinkan.

## 3. Visi, Misi, dan Positioning

### 3.1 Visi

Menjadi pusat pengelolaan aset digital pribadi dan profesional yang
aman, cerdas secara deterministik, fleksibel, dan dapat digunakan lintas
sistem operasi.

### 3.2 Misi

-   Menyatukan operasi file sehari-hari dan pekerjaan lanjutan dalam
    satu aplikasi.
-   Mengurangi pekerjaan manual melalui aturan dan otomasi lokal.
-   Membantu pengguna memahami, menemukan, membandingkan, dan merawat
    file.
-   Mempermudah penggunaan file dari berbagai perangkat dan sumber
    penyimpanan.
-   Memberikan pengalaman native tanpa ketergantungan wajib pada cloud.

### 3.3 Positioning

**Ultimate File Management System** untuk power user, developer, pekerja
profesional, content creator, fotografer, dan pengguna yang mengelola
banyak file serta perangkat.

### 3.4 Nilai utama

-   **Control:** kendali menyeluruh atas file dan operasi.
-   **Clarity:** pengguna memahami isi, status, hubungan, dan penggunaan
    storage.
-   **Efficiency:** operasi massal, pencarian, workspace, dan otomasi.
-   **Safety:** perlindungan terhadap kesalahan dan perubahan yang tidak
    diinginkan.
-   **Freedom:** bekerja secara lokal dan memilih sendiri konektivitas
    eksternal.

------------------------------------------------------------------------

## 4. Target Pengguna dan Kebutuhan

  -----------------------------------------------------------------------
  Segmen                  Masalah utama           Nilai GRID File Manager
  ----------------------- ----------------------- -----------------------
  Power user              Banyak file dan operasi Dual-pane, batch
                          berulang                operations, automation

  Developer / IT          Source, log,            Code/log preview, diff,
                          konfigurasi, arsip,     hashing, search
                          checksum                

  Content creator         Aset tersebar, banyak   Preview, comparison,
                          format, pemilihan hasil metadata, workspace

  Fotografer              RAW, EXIF, duplikat     RAW preview, histogram,
                          visual, arsip besar     visual duplicate

  Pekerja profesional     Dokumen, versi,         Workspace, notes,
                          invoice, proyek         timeline, document
                                                  preview

  Pengguna multi-device   Transfer dan akses      Device workspace, LAN
                          lintas perangkat        transfer, unified
                                                  storage
  -----------------------------------------------------------------------

### 4.1 Kebutuhan utama lintas segmen

-   Menemukan file dengan cepat.
-   Mengetahui apa yang memenuhi storage.
-   Melakukan operasi massal secara aman.
-   Mengurangi file sementara dan duplikat.
-   Mengelompokkan file berdasarkan pekerjaan tanpa memindahkan file.
-   Membuka dan memeriksa lebih banyak format dari satu tempat.
-   Memindahkan file antarperangkat tanpa harus mengunggah ke cloud.
-   Memastikan data privat tidak diproses di layanan eksternal tanpa
    izin.

------------------------------------------------------------------------

## 5. Platform dan Prinsip Native

Platform sasaran:

  -----------------------------------------------------------------------
  Platform                Teknologi awal yang     Distribusi utama
                          dipilih                 
  ----------------------- ----------------------- -----------------------
  Windows 10/11           C# + WinUI 3; Rust      EXE, MSI, MSIX,
                          untuk core bersama jika portable
                          terbukti sesuai         

  Linux                   Rust + GTK4/Libadwaita; DEB, RPM, AppImage,
                          integrasi               Flatpak, TAR.GZ
                          GIO/GLib/D-Bus          

  Android                 Kotlin + Jetpack        APK, AAB
                          Compose; Rust melalui   
                          JNI bila bermanfaat     

  macOS                   Swift + SwiftUI/AppKit; DMG, PKG, App bundle
                          Rust melalui C ABI bila 
                          bermanfaat              
  -----------------------------------------------------------------------

Pilihan ini merupakan baseline produk dan perlu dibuktikan melalui
technical spike sebelum dibekukan dalam `architecture.md`.

### 5.1 Aturan pengalaman native

-   Windows mengikuti pola Windows, termasuk Shell/context-menu
    integration yang aman.
-   Linux diuji pada GNOME dan KDE terlebih dahulu; dukungan desktop
    environment lain ditambahkan berdasarkan hasil pengujian.
-   Android menggunakan navigasi sentuh, SAF, izin storage, dan batasan
    background execution sesuai Android.
-   macOS mengikuti pola Finder, Quick Look, sandbox, dan
    security-scoped access bila diperlukan.
-   Shortcut, menu, dialog, drag-and-drop, notifikasi, dan installer
    mengikuti konvensi masing-masing OS.

### 5.2 Prinsip kesetaraan fitur

Kesetaraan produk tidak berarti semua platform harus memiliki
implementasi identik. Setiap fitur diberi capability level:

-   **Full:** kemampuan utama tersedia.
-   **Adapted:** tersedia dengan UX atau alur berbeda.
-   **Limited:** tersedia dengan batasan OS atau izin.
-   **Unavailable:** tidak didukung pada platform tersebut.

Perbedaan wajib dijelaskan dalam dokumentasi dan UI; jangan
menyembunyikan kegagalan di balik janji kompatibilitas universal.

------------------------------------------------------------------------

## 6. Model Produk dan Modul

GRID File Manager dibagi menjadi modul produk berikut. Modul dapat saling
menggunakan layanan inti, tetapi tidak boleh membangun ulang fungsi yang
sama secara terpisah.

### 6.1 Explorer & File Operations

Fungsi: - Navigasi direktori dan volume. - Single-pane dan dual-pane
desktop. - Tab dan multi-window desktop. - Breadcrumb, back/forward,
favorites, bookmarks. - Hidden files dan file properties. -
Multi-select, drag-and-drop, copy, move, rename, delete. - Batch rename
dan batch operations. - Context menu dan keyboard shortcuts. - File
operation preview, progress, cancel, dan error reporting. - File
permissions dan link handling sesuai platform. - Recent files dan quick
access.

Batasan: - File manager tidak boleh melewati permission OS. - Operasi
lintas volume dapat berubah menjadi copy lalu delete dan harus ditangani
secara aman. - Symlink, hard link, junction, shortcut, dan alias
memiliki semantik berbeda per OS. - Cancel tidak selalu berarti operasi
sudah dapat dibatalkan seketika.

### 6.2 Search & Indexing

Fungsi: - Pencarian nama dan path. - Filter ekstensi, tipe, ukuran,
tanggal, dan atribut. - Metadata search. - Full-text search untuk format
yang didukung. - Saved searches. - Virtual/smart folders. - Search
history. - Index status, pause, resume, rebuild, dan exclusion.

Tahap awal tidak menggunakan semantic AI search. Pencarian konten
menggunakan parser, extractor, OCR konvensional bila ditambahkan, serta
indeks lokal.

Prinsip: - Filesystem tetap sumber kebenaran. - Indeks dapat dibangun
ulang. - Indexing tidak boleh mengunci UI. - Pengguna dapat
mengecualikan lokasi sensitif atau besar. - Perubahan eksternal
dideteksi melalui watcher dan rekonsiliasi berkala.

### 6.3 File Lifecycle Manager

Fungsi: - Expiration date pada file/folder yang dipilih. -
Temporary-file label. - Reminder sebelum kedaluwarsa. - Rules untuk
lokasi tertentu. - Move to Trash atau quarantine sebagai tindakan
default. - Grace period dan pengecualian. - Riwayat tindakan dan
pembatalan jika masih memungkinkan.

Aturan keselamatan: - Penghapusan permanen tidak menjadi default. - File
sistem, file aplikasi, file yang sedang digunakan, dan lokasi sensitif
dikecualikan secara default. - Jadwal berjalan ketika aplikasi/layanan
memiliki izin dan perangkat aktif; tidak menjanjikan eksekusi tepat pada
detik tertentu. - Android memiliki keterbatasan background execution dan
akses storage.

### 6.4 Version Groups & File Comparison

Fungsi: - Mengelompokkan file yang kemungkinan merupakan versi dari
dokumen sama. - Mendeteksi nama/metadata yang mirip. - Exact hash
comparison. - Text diff untuk format teks yang didukung. - Structural
diff untuk format terstruktur yang didukung. - Image comparison. -
Metadata comparison. - Version notes dan label. - Snapshot atau export
riwayat.

Batasan: - Kemiripan bukan bukti bahwa file adalah versi yang sama. -
Tidak melakukan penggabungan otomatis terhadap dokumen asli. - Version
group pada tahap awal menyimpan referensi file asli. - Restore hanya
tersedia bila salinan/snapshot memang dibuat atau file masih tersedia.

### 6.5 Automation Engine

Fungsi: - Trigger berbasis file dibuat/diubah/dipindahkan, folder
dipantau, jadwal, atau tindakan manual. - Conditions berdasarkan nama,
ekstensi, ukuran, tanggal, metadata, dan lokasi. - Actions: rename,
move, copy, tag, hash, archive, notify, dan processing yang didukung. -
Rule templates. - Simple rules. - Visual no-code workflow builder. -
Dry-run, preview, approval, execution log, retry, dan error handling. -
Pause/disable workflow.

Contoh: 1. Trigger: file baru muncul di Downloads. 2. Condition: PDF dan
nama mengandung `Invoice`. 3. Action: rename menggunakan tanggal. 4.
Action: pindahkan ke folder Finance. 5. Action: tambahkan tag Invoice.
6. Action: catat hasil.

Ketentuan: - Tidak menjalankan script arbitrer secara default. - Tidak
menjalankan tindakan destruktif tanpa konfigurasi dan konfirmasi yang
jelas. - Memiliki permission scope untuk direktori dan tindakan. -
Menangani loop, konflik nama, file terkunci, dan event berulang. -
Background execution mengikuti kemampuan OS.

### 6.6 Batch Processing

Fungsi: - Image conversion dan resizing. - Image compression. - Video
transcoding/compression. - PDF merge/split/rotate bila library
memungkinkan. - Archive creation/extraction. - Metadata sanitization. -
Batch rename. - Checksum generation.

Prinsip: - Menggunakan processing backend atau plugin yang sesuai
format. - Tidak mengklaim menggantikan aplikasi editor profesional. -
Menampilkan estimasi, output, kualitas, dan ruang sementara bila dapat
dihitung. - Default menyimpan hasil sebagai file baru. - Memeriksa
lisensi, ukuran binary, keamanan parser, dan distribusi dependency.

### 6.7 Workspace & Context

Fungsi: - Project Bundles berbasis referensi file/folder. - Workspace
tanpa memindahkan lokasi asli. - Workspace tabs dan layout. - Notes dan
checklist. - Tags, status, warna, pin, dan template. - Recent
workspace. - Workspace activity. - Broken-reference detection.

Catatan: - Workspace menyimpan referensi dan metadata GRID File Manager. - Jika file
dipindah/diubah di luar GRID File Manager, referensi perlu direkonsiliasi. -
Workspace tidak boleh menggandakan isi file tanpa tindakan eksplisit.

### 6.8 Timeline & Activity History

Fungsi: - Timeline file berdasarkan created/modified metadata. - Riwayat
operasi yang dilakukan GRID File Manager. - Aktivitas yang diamati ketika watcher
aktif. - Filter tanggal, jenis aktivitas, folder, dan file. - Preview
file dari titik waktu tertentu bila snapshot tersedia.

Batasan: - GRID File Manager tidak dapat merekonstruksi seluruh sejarah filesystem
sebelum pemantauan dimulai. - Timestamp filesystem dapat berubah karena
copy, restore, timezone, atau aplikasi lain. - Timeline harus menandai
sumber dan tingkat kepastian aktivitas.

### 6.9 Notes, Tags & Metadata

Fungsi: - Notes pada file, folder, dan workspace. - Checklist dan
reminder. - User-defined tags. - Universal metadata lokal GRID File Manager. -
Filter berdasarkan tag. - Notes history.

Metadata GRID File Manager disimpan terpisah dari file asli secara default.
Penulisan metadata ke file hanya dilakukan melalui tindakan eksplisit
dan format yang didukung.

### 6.10 Storage Intelligence

Fungsi: - Storage overview. - Folder size analyzer. - Large-file
finder. - Exact duplicate detection. - Old/unused file candidates. -
File-type distribution. - Storage treemap. - Storage snapshots dan
growth comparison. - Temporary file candidates. - Review queue sebelum
cleanup.

Jenis deteksi: - **Exact duplicate:** hash identik. - **Visual
duplicate:** perceptual hashing atau algoritma gambar konvensional. -
**Near duplicate:** ukuran, metadata, atau kemiripan visual dengan
ambang yang dapat dijelaskan. - **Semantic duplicate:** tidak termasuk
tahap awal karena memerlukan AI/ML; hanya dapat dipertimbangkan sebagai
fase riset terpisah dan tidak boleh menjadi dependency produk.

Rekomendasi penghapusan tidak pernah dilakukan otomatis tanpa
persetujuan.

### 6.11 Dependency Guard

Fungsi bertahap: - Mendeteksi file yang sedang dibuka/digunakan jika OS
menyediakan informasi tersebut. - Mencari referensi dalam format
proyek/config yang secara eksplisit didukung. - Melacak referensi dalam
workspace GRID File Manager. - Integrasi aplikasi melalui extension bila tersedia.

Batasan: - Tidak ada deteksi universal untuk semua aplikasi dan semua
format. - Peringatan harus menggunakan bahasa "possible
reference/dependency", bukan klaim kepastian. - Level deteksi dan sumber
bukti ditampilkan kepada pengguna.

### 6.12 Universal Preview Engine

Preview engine adalah subsistem mandiri dengan format registry,
decoder/renderer, metadata extraction, thumbnail cache, dan plugin
interface.

Format dan kemampuan target:

**Images** - JPG/JPEG, PNG, WebP, GIF, BMP, SVG, TIFF. - RAW: CR2/CR3,
NEF, ARW, DNG dan format lain sesuai library. - HEIC/HEIF, AVIF, JPEG XL
sesuai dukungan platform/library. - EXIF, histogram, color profile,
exposure dan lens metadata jika tersedia.

**Design** - PSD/PSB: preview dan layer inspection sesuai decoder. - AI:
preview jika file memiliki embedded PDF/compatible preview. - EPS:
preview melalui renderer yang sesuai. - Sketch dan FIG: hanya setelah
dukungan format/API dan lisensi diverifikasi. - Tidak menjanjikan
editing penuh.

**3D** - GLB/glTF dan STL sebagai prioritas awal. - OBJ sebagai format
tambahan. - FBX/USD/USDZ setelah evaluasi format, renderer, lisensi, dan
kompleksitas. - Rotate, zoom, pan, wireframe, material/texture
inspection, polygon count jika tersedia.

**Documents** - PDF, DOCX, XLSX, PPTX, ODT, ODS, ODP. - EPUB dan format
ebook lain setelah evaluasi. - Text selection, search, copy, page
navigation, table of contents bila tersedia. - Tidak menjamin rendering
identik dengan aplikasi pembuat dokumen.

**Code & text** - TXT, MD, JSON, XML, YAML, CSV, log, dan bahasa
pemrograman populer. - Syntax highlighting, line number, search, word
wrap, JSON tree. - Preview aman tanpa menjalankan kode atau script.

**Data** - CSV, TSV, JSONL/NDJSON, Parquet. - Sorting/filtering dan
profiling terbatas. - Streaming, pagination, dan virtual scrolling. -
Tidak memuat seluruh file gigabita ke RAM.

### 6.13 Preview Actions

Fungsi: - Image annotation. - PDF highlight, comment, drawing. -
Signature placement. - OCR konvensional untuk menyalin teks dari
gambar. - Background removal sebagai fitur lanjutan berbasis model lokal
non-cloud hanya jika biaya distribusi, ukuran model, performa, dan
lisensi layak. - Split-screen comparison 2--4 file. - Synchronized
zoom. - Difference view. - Save as new file.

Pembedaan: - Gambar tanda tangan yang ditempelkan ke dokumen bukan
otomatis tanda tangan elektronik tersertifikasi atau digital signature
berbasis sertifikat. - OCR dan background removal tidak memakai API
AI/cloud pada tahap awal. Background removal tidak termasuk MVP dan
dapat ditunda jika membutuhkan model ML yang terlalu besar atau biaya
maintenance tinggi.

### 6.14 Security Center

Fungsi: - Encrypted vault. - Vault terpisah dan hidden entry sebagai
lapisan UX, bukan pengganti enkripsi. - Password-based key derivation. -
OS keystore/keychain integration. - Biometric unlock jika didukung. -
Auto-lock. - Recovery key. - Checksum dan integrity verification. -
Metadata sanitization. - Security activity history.

Ketentuan: - Gunakan algoritma dan library kriptografi teruji. - Kunci
tidak disimpan dalam plaintext. - Jelaskan risiko kehilangan
password/recovery key. - Hidden vault tidak boleh dipasarkan sebagai
perlindungan terhadap forensic analysis. - Secure deletion tidak boleh
dijamin pada SSD/flash storage karena wear leveling dan karakteristik
media.

### 6.15 Connectivity & Unified Storage

Jenis koneksi:
- Local LAN/P2P antara perangkat GRID File Manager.
- **GRID Private Cloud**, layanan cloud resmi yang dioperasikan GRID File Manager.
- SMB, SFTP, dan WebDAV untuk storage yang didukung.
- NAS melalui protokol yang sesuai.
- Google Drive/OneDrive melalui provider API atau mekanisme resmi, jika dikembangkan dan pengguna mengotorisasi koneksi.

Unified Storage Explorer menampilkan storage berbeda dalam satu antarmuka tanpa mengklaim semuanya menjadi satu filesystem fisik.

Mode akses:
- Direct access.
- Temporary cache.
- Offline metadata snapshot.
- Cloud sync untuk lokasi yang dipilih pengguna.

#### GRID Private Cloud

GRID File Manager menyediakan layanan cloud opsional, dengan akun dan ruang penyimpanan privat untuk setiap pengguna atau organisasi. Layanan ini merupakan produk/layanan GRID File Manager sendiri, bukan sekadar tampilan untuk cloud pihak ketiga.

**Persyaratan isolasi pelanggan:**
- Setiap pengguna/organisasi memiliki tenant boundary dan namespace penyimpanan yang terpisah.
- File, folder, thumbnail, metadata, indeks pencarian, versi, trash, dan backup milik satu tenant tidak boleh dapat diakses tenant lain.
- Setiap permintaan API wajib memvalidasi identitas dan otorisasi tenant di sisi server. Menyembunyikan item di UI bukan kontrol keamanan.
- Isolasi berlaku pada upload, download, preview, search, share, restore, export, cache, backup, dan proses dukungan.
- URL object/file tidak boleh menjadi pengganti autentikasi dan otorisasi.
- Kunci enkripsi dan kredensial dikelola dengan pemisahan yang sesuai. Pilihan encryption-at-rest dan kemungkinan end-to-end encryption harus dirinci di `architecture.md`.
- Staf/operator GRID File Manager tidak memiliki akses rutin untuk membaca isi file pelanggan. Akses dukungan darurat, bila disediakan, harus terbatas, memiliki alasan, diaudit, dan dijelaskan dalam kebijakan layanan.
- Pengguna dapat mengunduh/mengekspor data dan menghapus data sesuai kebijakan retensi yang transparan.
- Kuota, version retention, trash retention, backup, dan batas transfer ditentukan per paket.
- Pengguna memilih folder/file yang disinkronkan; tidak ada upload otomatis tanpa konfigurasi dan persetujuan.
- File lokal tetap dapat digunakan saat offline. Perubahan cloud disinkronkan kembali ketika koneksi tersedia, dengan penanganan konflik yang jelas.

**Makna “penyimpanan tidak shared”:** secara produk dan kontrol akses, ruang data Pelanggan A dan Pelanggan B sepenuhnya terpisah. Infrastruktur fisik dapat memakai cluster atau storage pool yang sama demi efisiensi, tetapi setiap objek dan metadata wajib memiliki tenant ownership dan pemeriksaan akses yang ketat. Jika pelanggan membutuhkan isolasi fisik khusus, GRID File Manager dapat menawarkan dedicated storage/tenant sebagai paket enterprise.

Isolasi harus diuji terhadap kesalahan konfigurasi, IDOR/BOLA, kebocoran pencarian, cache, thumbnail, backup, restore, dan akses administratif.

#### Sinkronisasi dan konflik

- Pengguna dapat memilih folder yang disinkronkan per perangkat.
- Perubahan lokal dan cloud memiliki status yang terlihat.
- Konflik tidak boleh diselesaikan dengan menimpa file secara diam-diam.
- Sediakan pilihan keep both, compare, atau choose version.
- Pengguna dapat pause/resume sync dan mengecualikan tipe/lokasi tertentu.
- Cloud quota dan status koneksi harus terlihat jelas.

### 6.16 Instant Share & Collaboration

Mode: - Local Share pada jaringan lokal. - Direct Remote Share bila
koneksi langsung memungkinkan. - Relay Share opsional bila dibutuhkan
untuk melewati NAT/CGNAT.

Fungsi: - Temporary share. - Expiration. - Password/token. - Download
limit. - Revoke access. - Transfer status. - Audit lokal.

Penting: - Remote share melalui internet mungkin membutuhkan rendezvous
atau relay. - Relay dapat melihat metadata koneksi dan berpotensi
membawa trafik; desain harus meminimalkan metadata dan mengenkripsi
transfer end-to-end. - Tidak mengklaim layanan remote sharing sepenuhnya
serverless. - Endpoint publik dan domain bukan bagian dari fitur offline
dasar.

Comments: - Komentar dan thread disimpan dalam metadata
GRID File Manager/workspace. - Tidak ditanam ke file asli secara default. -
Sinkronisasi komentar memerlukan mekanisme berbagi workspace yang
terpisah.

### 6.17 Plugin & Extension System

Tujuan: - Menambah decoder, renderer, processor, provider storage, dan
integrasi aplikasi tanpa membesarkan core secara berlebihan.

Kategori: - Preview extensions. - Processing extensions. - Storage
connectors. - Application integrations. - Workflow actions.

Persyaratan: - Manifest dan versi. - Capability/permission
declaration. - Signature atau integrity verification. - Compatibility
check. - Sandboxing sesuai kemampuan platform. - Disable/uninstall. -
Update policy. - Lisensi dan provenance dependency.

Plugin arbitrary code tidak boleh diberi akses penuh secara default.
Model sandbox dan batas kemampuan perlu ditetapkan di `architecture.md`.

------------------------------------------------------------------------

## 7. Fitur Tanpa AI: Kebijakan Tahap Awal

Kebijakan ini merupakan keputusan produk yang tegas.

### 7.1 Tidak termasuk tahap awal

-   LLM lokal maupun cloud.
-   API AI berbayar.
-   Semantic embedding search.
-   Semantic duplicate detection berbasis model.
-   AI-generated filename atau folder.
-   AI assistant.
-   AI document summarization.
-   Generative background removal.
-   Cloud inference.

### 7.2 Alternatif non-AI

  Kebutuhan          Pendekatan awal
  ------------------ -----------------------------------------------
  Search             Filename, metadata, full-text index
  Duplicate          Hash dan perceptual hash
  Version grouping   Nama, metadata, hash, text diff
  Image grouping     EXIF, tanggal, folder, perceptual hash
  Smart naming       Template, metadata, regex, sequential naming
  OCR                OCR engine konvensional lokal bila layak
  Automation         Rule/condition/action deterministic
  Document preview   Parser dan renderer khusus format
  Dependency         OS file-use signals dan known-format scanning

### 7.3 Syarat mempertimbangkan AI di masa depan

AI hanya boleh dipertimbangkan bila: 1. Ada kebutuhan pengguna yang
terbukti tidak terselesaikan secara memadai dengan algoritma non-AI. 2.
Ada permintaan pasar dan alasan monetisasi yang jelas. 3. Biaya
pengembangan, distribusi model, update, dan dukungan dapat dihitung. 4.
Pemrosesan lokal menjadi pilihan utama jika layak. 5. Fitur AI bersifat
opsional dan tidak mengurangi fungsi offline inti. 6. Pengguna memahami
kapan model berjalan dan data apa yang diproses.

Tidak ada komitmen untuk menambahkan AI pada roadmap produk.

------------------------------------------------------------------------

## 8. Prioritas Pengembangan

Prioritas berikut adalah urutan produk, bukan jaminan semua fitur
tersedia di semua OS pada satu tanggal rilis.

-   **P0 --- MVP foundation:** wajib untuk produk awal.
-   **P1 --- Differentiation:** fitur pembeda utama setelah fondasi
    stabil.
-   **P2 --- Advanced:** fitur lanjutan setelah validasi produk.
-   **P3 --- Experimental:** perlu riset, integrasi khusus, atau bukti
    pasar tambahan.

### 8.1 P0 --- MVP

1.  Native Explorer dan navigasi.
2.  File operations dasar.
3.  Dual-pane dan tabs pada desktop.
4.  Batch rename dan batch operations dasar.
5.  Basic file inspector.
6.  Checksum SHA-256.
7.  Exact duplicate detection.
8.  Storage overview dan large-file finder.
9.  Universal tags.
10. Project Bundles/workspace berbasis referensi.
11. Basic search dan metadata filters.
12. Code/text/Markdown preview.
13. Basic archive support.
14. Operation history dan safe-operation preview.
15. Local database dan rebuildable index.

### 8.2 P1 --- Fitur Pembeda Utama

1.  Folder rules dan automation dasar.
2.  Visual workflow builder.
3.  File expiration manager.
4.  Visual duplicate detection.
5.  Storage treemap dan snapshots.
6.  Workspace notes/checklists.
7.  Visual timeline.
8.  Folder X-Ray.
9.  PDF/Office preview.
10. RAW/image preview dasar.
11. CSV/log preview dengan streaming.
12. Metadata sanitization.
13. Encrypted vault.
14. P2P local transfer.
15. Image/PDF annotation.
16. Split-screen comparison.
17. Batch image processing.
18. Smart file naming berbasis template/metadata.
19. Version groups dan text diff dasar.

### 8.3 P2 --- Advanced Capabilities

1.  Unified Storage Explorer.
2.  SMB/SFTP/WebDAV connectors.
3.  Cloud provider connectors.
4.  Clipboard Bridge dan Dropzone.
5.  Node-Graph View.
6.  3D model preview.
7.  PSD/design preview lanjutan.
8.  Parquet viewer dan data profiling.
9.  OCR lokal.
10. Advanced version comparison.
11. Snapshot/backup lanjutan.
12. Instant Share jarak jauh.
13. Workspace collaboration/comments.
14. Semantic-free near-duplicate enhancements.
15. Plugin/extension ecosystem.
16. Advanced PDF/document comparison.
17. Local device management.

### 8.4 P3 --- Eksperimental

1.  Dependency Guard untuk aplikasi spesifik.
2.  Integrasi Adobe atau aplikasi profesional tertentu.
3.  Advanced design formats dengan dukungan terbatas.
4.  Advanced 3D formats.
5.  Background removal lokal.
6.  Advanced remote relay ecosystem.
7.  AI capabilities --- hanya jika keputusan produk masa depan
    menyetujuinya; bukan komitmen roadmap.

------------------------------------------------------------------------

## 9. Strategi Rilis

### Release 0 --- Technical Proof of Concept

Tujuan: - Membuktikan native UI dan akses filesystem. - Membuktikan
integrasi core bersama jika dipilih. - Mengukur performa scan dan
operasi. - Menguji file operation safety.

Output: - Prototype Windows dan Linux. - Proof of concept Rust core. -
Benchmark awal. - Daftar risiko teknis.

### Release 1 --- Desktop MVP

Target: - Windows dan Linux.

Fokus: - Explorer. - Search dasar. - Batch operations. - Duplicate
detection. - Storage overview. - Workspace. - Code/text preview. -
Operation history.

Kriteria: - Tidak ada kehilangan data akibat bug yang diketahui dalam
skenario pengujian. - Operasi besar tidak membekukan UI. - Index dapat
dihentikan dan dibangun ulang. - Installer dan uninstall teruji.

### Release 2 --- Desktop Differentiation

Fokus: - Automation. - File lifecycle. - Preview engine yang lebih
luas. - Timeline. - Notes. - Metadata sanitization. - Vault. - Image
comparison.

### Release 3 --- Android Native

Fokus: - File browsing native. - Storage access sesuai izin Android. -
Search dan indexing yang sesuai batasan background. - Archive. -
Preview. - Secure vault. - P2P transfer.

Android tidak harus memiliki seluruh kemampuan desktop. Prioritaskan
alur mobile yang benar-benar relevan.

### Release 4 --- Connectivity & Advanced Desktop

Fokus: - LAN device ecosystem. - Unified storage. - Remote share. -
Advanced format preview. - Plugin foundation. - NAS dan cloud connectors
yang dipilih.

### Release 5 --- macOS

Fokus: - Native Finder-like experience. - Quick Look dan integrasi
sistem. - Security-scoped access. - Porting fitur yang telah
tervalidasi.

### Release 6 --- Commercial Maturity

Fokus: - Installer/update maturity. - Signing dan release security. -
Licensing. - Documentation. - Support process. - Compatibility matrix. -
Performance regression testing.

Durasi setiap release ditentukan setelah proof of concept, ukuran tim,
dan cakupan dukungan platform diketahui. Blueprint ini tidak mengunci
estimasi tanggal yang belum tervalidasi.

------------------------------------------------------------------------

## 10. Model Bisnis dan Biaya

### 10.1 Prinsip monetisasi

-   Fungsi file manager dasar tetap berguna tanpa akun.
-   Tidak mewajibkan cloud subscription untuk fitur lokal.
-   Paid tier menjual kemampuan produktivitas lanjutan, bukan akses
    terhadap file pengguna.
-   Lisensi harus transparan tentang perangkat dan platform yang
    dicakup.

### 10.2 Paket hipotetis

  -----------------------------------------------------------------------
  Paket                               Contoh isi
  ----------------------------------- -----------------------------------
  Free                                Explorer, basic search, file
                                      operations, basic preview

  Pro                                 Advanced search, storage analytics,
                                      duplicate tools, batch operations

  Professional                        Automation, advanced preview,
                                      vault, metadata tools

  Ultimate                            Advanced connectivity, plugin
                                      capabilities, professional tools
  -----------------------------------------------------------------------

Harga belum ditetapkan. Harga harus divalidasi melalui riset
willingness-to-pay, biaya distribusi, dukungan, dan kebijakan toko
aplikasi.

### 10.3 Pengendalian biaya dan model cloud

GRID File Manager tidak mengeluarkan biaya AI pada tahap awal. Namun, karena GRID File Manager akan menawarkan Private Cloud sendiri, biaya infrastruktur cloud menjadi bagian dari model bisnis dan harus dikendalikan melalui kuota, paket, dan pemantauan biaya.

Prioritas:
- Tidak ada biaya API AI.
- Fungsi file lokal tidak bergantung pada backend.
- GRID Private Cloud tersedia sebagai layanan opsional berbayar.
- Setiap pelanggan mendapat ruang data privat dan kuota sesuai paket.
- Gunakan library open-source yang lisensi dan biaya distribusinya telah diperiksa.
- Konektor cloud pihak ketiga dan relay remote menjadi modul opsional.
- Hindari mengembangkan codec/decoder sendiri jika library tepercaya tersedia.
- Ukur ukuran installer, konsumsi RAM/CPU, storage cloud, bandwidth/egress, backup, dan maintenance.

Biaya potensial:
- Object/file storage dan kapasitas metadata.
- Bandwidth dan egress.
- Backup, replication, dan disaster recovery.
- Database, indexing, cache, dan thumbnail.
- Authentication, monitoring, logging, dan security audit.
- Domain, TLS, code signing, dan notarization.
- Infrastruktur website, dokumentasi, dan distribusi.
- Relay/rendezvous jika remote sharing diluncurkan.
- Dukungan pelanggan dan pemeliharaan dependency.

Paket cloud harus memiliki kuota storage, batas transfer atau fair-use policy, retensi trash/version, dan kebijakan backup yang jelas. Harga harus dihitung dari total biaya storage, request, bandwidth, backup, dan dukungan—bukan hanya harga kapasitas disk.

## 11. Quality, Safety, dan Acceptance Criteria

### 11.1 File operation safety

Setiap operasi berisiko harus menyediakan: - Preview dampak. -
Konfirmasi sesuai tingkat risiko. - Progress. - Error detail yang dapat
dipahami. - Cancel jika aman. - Operation journal. - Recovery path bila
tersedia.

### 11.2 Performance

Skenario benchmark: - Direktori berisi 100.000 file. - Struktur folder
dalam. - File berukuran besar. - Volume lambat atau eksternal. - Banyak
perubahan file selama indexing. - Banyak operasi paralel.

Target angka performa ditentukan setelah baseline perangkat uji
disepakati. Tidak boleh mengiklankan angka tanpa hasil benchmark yang
dapat direproduksi.

### 11.3 Reliability

-   Index dapat direbuild.
-   Database corruption tidak boleh merusak file asli.
-   Operasi terputus harus dapat didiagnosis.
-   Konflik nama ditangani secara eksplisit.
-   Symlink dan path traversal ditangani aman.
-   Archive extraction melindungi dari path traversal dan decompression
    abuse.
-   Preview parser diperlakukan sebagai attack surface dan diuji.

### 11.4 Privacy dan Cloud Isolation

- File dan indeks lokal tidak diunggah ke cloud secara default.
- GRID Private Cloud bersifat opsional dan setiap tenant terisolasi.
- Tidak ada telemetry konten.
- Telemetry diagnostik, jika kelak ada, harus opt-in dan tidak menyertakan nama/path/isi file.
- Koneksi cloud, sinkronisasi, dan remote sharing memerlukan persetujuan eksplisit.
- Setiap permintaan cloud wajib melewati autentikasi dan otorisasi tenant.
- Pengujian otomatis harus membuktikan tenant A tidak dapat membaca atau memodifikasi data tenant B.
- Isolasi mencakup file, metadata, search, preview, thumbnail, cache, backup, restore, dan proses dukungan.
- Log lokal maupun server tidak menyimpan rahasia atau isi file tanpa kebutuhan.

## 12. Risiko Produk dan Mitigasi

  -----------------------------------------------------------------------
  Risiko                  Dampak                  Mitigasi
  ----------------------- ----------------------- -----------------------
  Scope terlalu luas      Rilis tertunda,         P0/P1/P2/P3 dan release
                          kualitas turun          gate

  Perbedaan API OS        Perilaku tidak          Platform adapters dan
                          konsisten               capability matrix

  Parser/decoder berisiko Crash atau kerentanan   Library tepercaya,
                                                  sandbox, fuzzing

  Index stale             Hasil pencarian keliru  Watcher,
                                                  reconciliation, rebuild

  Operasi destruktif      Kehilangan data         Preview, Trash,
                                                  journal, confirmation

  Background limits       Jadwal tidak tepat      Jelaskan batasan dan
  Android                 waktu                   gunakan API resmi

  Format proprietary      Preview tidak lengkap   Prioritaskan format
                                                  terbuka dan dukungan
                                                  yang terverifikasi

  Lisensi dependency      Risiko distribusi       License review sebelum
                          komersial               adopsi

  P2P/NAT                 Transfer remote gagal   Local-first, direct +
                                                  optional relay

  Plugin berbahaya        Kebocoran/kerusakan     Permission model dan
                          data                    sandbox

  AI cost creep           Biaya sebelum ada       Tidak ada AI dalam
                          pelanggan               tahap awal
  -----------------------------------------------------------------------

------------------------------------------------------------------------

## 13. Prinsip Penambahan Fitur di Masa Depan

Setiap usulan fitur baru harus melalui proses berikut.

### Gate 1 --- Problem Validation

Dokumentasikan: - Siapa pengguna yang mengalami masalah? - Masalah apa
yang diselesaikan? - Seberapa sering masalah terjadi? - Bagaimana
pengguna mengatasinya sekarang? - Apa nilai yang membuat mereka memilih
GRID File Manager?

Fitur tidak diterima hanya karena menarik secara teknis.

### Gate 2 --- Product Fit

Pastikan fitur: - Sesuai visi GRID File Manager. - Tidak menduplikasi fitur yang
sudah ada. - Memiliki hubungan jelas dengan modul produk. - Tidak
merusak prinsip offline/privacy/native-first.

### Gate 3 --- Platform Feasibility

Dokumentasikan per platform: - API yang tersedia. - Permission dan
sandbox. - Perbedaan UX. - Keterbatasan background. - Dependency dan
lisensi. - Performa dan konsumsi storage.

### Gate 4 --- Cost & Maintenance

Perkirakan: - Waktu implementasi. - Biaya dependency atau layanan. -
Ukuran installer. - Beban maintenance. - Risiko keamanan. - Kebutuhan
support. - Dampak pada platform lain.

Fitur yang memerlukan cloud, relay, model, atau layanan berbayar harus
menyatakan biaya operasional dan siapa yang menanggungnya.

### Gate 5 --- Safety & Privacy Review

Tentukan: - Apakah fitur membaca atau mengubah file? - Apakah ada
tindakan destruktif? - Apakah data meninggalkan perangkat? - Apakah
perlu permission baru? - Bagaimana pembatalan dan recovery? - Bagaimana
pengguna mengetahui apa yang terjadi?

### Gate 6 --- Prototype & Validation

Bangun prototype terbatas untuk membuktikan: - Alur pengguna. -
Kelayakan API. - Performa. - Kualitas output. - Kompatibilitas format. -
Failure handling.

### Gate 7 --- Release Decision

Fitur hanya masuk release jika: - Acceptance criteria terpenuhi. -
Pengujian lintas platform yang relevan lulus. - Dokumentasi tersedia. -
Dependency dan lisensi diperiksa. - Risiko yang diketahui diterima dan
dijelaskan.

### Template proposal fitur

Setiap fitur baru harus mempunyai:

1.  Nama fitur.
2.  Masalah pengguna.
3.  Target pengguna.
4.  Use case utama.
5.  Functional requirements.
6.  Non-functional requirements.
7.  Platform support matrix.
8.  Permission dan privacy impact.
9.  Dependency dan lisensi.
10. Cost/maintenance estimate.
11. Risiko dan failure modes.
12. Acceptance criteria.
13. Prioritas dan release target.

------------------------------------------------------------------------

## 14. Product Governance dan Dokumentasi

Dokumen produk dikelola terpisah:

  -----------------------------------------------------------------------
  Dokumen                             Tanggung jawab
  ----------------------------------- -----------------------------------
  `blueprint.md`                      Visi, scope, modul, prioritas,
                                      roadmap, keputusan produk

  `architecture.md`                   Komponen, data flow, API, database,
                                      FFI, platform integration, security
                                      architecture

  `design-system.md`                  Visual language, design tokens, UI
                                      components, interaction patterns,
                                      accessibility
  -----------------------------------------------------------------------

Perubahan fitur harus memperbarui blueprint terlebih dahulu. Perubahan
teknis kemudian dicatat di architecture, dan perubahan UI dicatat di
design system.

### Status keputusan

-   **Accepted:** keputusan produk disepakati.
-   **Proposed:** masih berupa usulan.
-   **Validated:** telah dibuktikan melalui prototype atau pengujian.
-   **Deferred:** sengaja ditunda.
-   **Rejected:** tidak akan dikerjakan dalam scope saat ini.

Blueprint ini adalah baseline awal. Keputusan yang masih memerlukan
pembuktian teknis tidak boleh dianggap sudah tervalidasi.

------------------------------------------------------------------------

## 15. Definisi Keberhasilan Produk

GRID File Manager berhasil pada tahap awal apabila:

1. Pengguna dapat mengelola file sehari-hari dengan nyaman melalui aplikasi native.
2. Operasi massal aman dan dapat dipahami.
3. Pencarian dan indexing tidak menghambat penggunaan aplikasi.
4. Duplicate detection memberikan hasil yang dapat diverifikasi.
5. Workspace membantu mengelompokkan pekerjaan tanpa memindahkan file asli.
6. Preview mendukung format prioritas dengan kualitas yang dapat diterima.
7. Fungsi inti lokal tetap berjalan tanpa internet.
8. Tidak ada ketergantungan biaya AI atau cloud untuk fungsi inti lokal.
9. GRID Private Cloud tersedia secara opsional dengan isolasi tenant yang telah diuji.
10. Pengujian keamanan membuktikan pelanggan tidak dapat mengakses data pelanggan lain.
11. Installer dan proses update sesuai kebiasaan setiap OS.
12. Produk mempunyai alasan yang jelas untuk dipilih dibanding file manager bawaan.

------------------------------------------------------------------------

## 16. Keputusan Produk Saat Ini

Keputusan yang menjadi baseline:

- GRID File Manager adalah Ultimate File Management System.
- Target jangka panjang: Windows, Linux, Android, dan macOS.
- Setiap platform menggunakan teknologi dan pengalaman native.
- Shared core dapat menggunakan Rust setelah proof of concept.
- Offline-first dan privacy-first.
- Tidak ada fitur AI pada tahap awal.
- Fungsi file lokal tidak membutuhkan backend atau akun.
- GRID Private Cloud disediakan sebagai layanan opsional resmi dari GRID File Manager.
- Setiap pengguna/organisasi memiliki ruang cloud privat; tidak ada akses lintas pelanggan.
- Cloud sync hanya berjalan untuk file/folder yang dipilih pengguna.
- Remote sharing dan konektor cloud pihak ketiga bersifat opsional dan transparan.
- Fitur inti lokal tetap berfungsi tanpa internet.
- Automation, Workspace, Storage Intelligence, dan Universal Preview menjadi diferensiasi utama.
- Semua fitur baru mengikuti feature governance pada dokumen ini.

## 17. Langkah Berikutnya

Setelah katalog fitur dan prioritas produk disetujui, pekerjaan
berikutnya adalah:

1.  Meninjau dan mengunci scope MVP.
2.  Menentukan platform pertama untuk proof of concept.
3.  Menyusun `architecture.md` berdasarkan modul dan keputusan produk
    pada blueprint ini.
4.  Menyusun `design-system.md` setelah struktur pengalaman dan pola
    interaksi disepakati.
5.  Membuat backlog terukur beserta acceptance criteria per fitur.

**Prinsip penutup:** GRID File Manager tidak perlu menjadi aplikasi dengan fitur
terbanyak. GRID File Manager harus menjadi sistem pengelolaan file yang paling dapat
diandalkan untuk pekerjaan yang memang ingin diselesaikannya.
