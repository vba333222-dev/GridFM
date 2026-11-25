# GRID File Manager — Design System

**Document:** `design-system.md`  
**Product:** GRID File Manager  
**Version:** 1.0  
**Status:** Proposed visual and interaction baseline for AI agents and product design  
**Prepared:** 14 November 2026  
**Applies to:** Windows, Linux, Android, macOS  
**Related documents:** `blueprint.md`, `architecture.md`, `SRS.md`, `Development-Roadmap.md`, `Testing-Strategy.md`

---

## 1. Purpose and priority

Dokumen ini menjadi sumber acuan utama bagi AI agent, designer, dan developer saat membuat atau mengubah UI GRID File Manager.

Setiap UI yang dibuat harus:
- konsisten dengan identitas GRID File Manager;
- menggunakan palette Storm Grey, Matte Black, dan Safety Orange;
- memanfaatkan warna pendukung pastel yang tenang dan tidak neon;
- modern, rapi, profesional, dan cocok untuk aplikasi produktivitas/file management;
- nyaman untuk penggunaan lama;
- mengikuti pola interaksi native pada Windows, Linux, Android, dan macOS;
- mengutamakan keterbacaan, hierarchy, kecepatan kerja, dan kejelasan status;
- tidak terlihat seperti template dashboard generik atau hasil AI yang asal menambahkan dekorasi.

**Urutan prioritas saat ada konflik:** usability dan aksesibilitas → native platform conventions → information hierarchy → brand styling → decorative treatment.

Jangan mengorbankan fungsi, keterbacaan, atau konsistensi native hanya demi mengejar tampilan visual.

## 2. Brand direction

### 2.1 Brand personality

GRID File Manager harus terasa:

- **Confident:** kuat, stabil, dan dapat diandalkan.
- **Precise:** informasi tersusun jelas dan akurat.
- **Practical:** setiap elemen visual memiliki fungsi.
- **Refined:** modern dan detail, tetapi tidak berlebihan.
- **Calm:** nyaman dilihat dalam sesi kerja panjang.
- **Technical without intimidation:** terlihat profesional untuk power user, tetapi tetap mudah dipahami pengguna umum.

### 2.2 Visual direction

Gunakan pendekatan **Modern Utility Workspace**:

- layout terstruktur dengan sidebar, toolbar, workspace, dan inspector;
- typography yang jelas dan tidak terlalu dekoratif;
- permukaan netral dengan hierarki halus;
- garis pembatas tipis dan spacing konsisten;
- warna brand digunakan secara terukur;
- status dan feedback menggunakan pastel berkontras cukup;
- komponen fungsional lebih diutamakan daripada kartu dekoratif;
- iconography sederhana, konsisten, dan familiar.

GRID bukan social app, bukan AI dashboard, dan bukan landing page marketing. UI harus mengutamakan file, folder, metadata, lokasi, tindakan, dan status operasi.

### 2.3 What GRID should not look like

Hindari secara tegas:

- neon, cyberpunk, high-saturation glow, atau warna fluorescent;
- gradient mesh, aurora background, atau gradient dekoratif di seluruh halaman;
- glassmorphism sebagai gaya default;
- efek blur/transparency yang mengurangi keterbacaan;
- dashboard berisi kartu-kartu besar tanpa kebutuhan;
- rounded pill pada semua tombol, panel, dan input;
- heading raksasa dengan ruang kosong berlebihan;
- terlalu banyak floating panels;
- shadow tebal dan elevation berlapis-lapis;
- icon berwarna-warni tanpa makna;
- emoji sebagai icon UI;
- ilustrasi robot, sparkle, magic wand, atau ornamen yang memberi kesan AI-generated;
- skeleton shimmer yang terus bergerak;
- angka statistik besar yang tidak relevan dengan task pengguna;
- tombol gradient dengan teks putih yang kontrasnya rendah;
- warna status yang hanya dibedakan melalui warna tanpa label atau icon.

**Prinsip:** visual polish berasal dari alignment, spacing, typography, contrast, proportion, dan detail interaction—bukan dari efek dekoratif.

## 3. Color system

### 3.1 Primary brand palette

Warna utama yang ditetapkan:

| Name | Hex | Role |
|---|---|---|
| Storm Grey | `#5A6068` | Structural neutral, secondary text, icon, navigation and utility identity |
| Matte Black | `#1C1D20` | Primary text, strong contrast, headings, dark structural elements |
| Safety Orange | `#FF5F00` | Brand accent, primary action, selected/active emphasis, progress and focus treatment |

### 3.2 Brand color ratio

Gunakan proporsi identitas warna berikut sebagai **panduan dominasi visual keseluruhan**, bukan hitungan literal setiap pixel di semua layar:

| Allocation | Color family | Purpose |
|---:|---|---|
| 60% | Storm Grey family | Fondasi visual, neutral surfaces, borders, muted controls, secondary hierarchy |
| 20% | Matte Black family | Text, high-contrast structure, headings, strong navigation |
| 10% | Safety Orange family | Primary action dan emphasis yang memang penting |
| 10% | Pastel support palette | Status, contextual highlight, category tint, dan visual distinction seperlunya |

**Interpretasi penting untuk AI agent:**
- Rasio ini mengatur identitas visual brand secara keseluruhan.
- Untuk light theme, gunakan tint Storm Grey yang sangat terang sebagai background dominan; jangan mengecat 60% layar dengan Storm Grey `#5A6068` yang solid.
- Safety Orange adalah aksen utama, bukan warna untuk semua icon, semua link, semua border, atau semua selected row.
- Dalam satu tampilan kerja normal, area Safety Orange harus tetap terbatas. Jangan memaksakan 10% pixel coverage jika hasilnya terlalu ramai.
- Warna pastel digunakan sebagai support, tidak semua semantic color harus tampil bersamaan.

### 3.3 Neutral palette — Storm Grey family

Gunakan family ini untuk background, surface, separators, secondary text, dan disabled states.

| Token | Hex | Intended use |
|---|---|---|
| `storm-50` | `#F4F5F5` | Soft neutral surface |
| `storm-100` | `#E8EAEC` | Subtle hover/selected neutral |
| `storm-200` | `#D4D8DC` | Soft divider and neutral container |
| `storm-300` | `#BBC1C7` | Secondary border |
| `storm-400` | `#8A929B` | Muted icon/decorative neutral; do not use for small body text on light surfaces without contrast check |
| `storm-500` | `#5A6068` | Brand Storm Grey |
| `storm-600` | `#484F57` | Strong neutral text/icon |
| `storm-700` | `#383E45` | Deep neutral structure |
| `storm-800` | `#2A2F35` | Dark elevated neutral |

### 3.4 Matte Black family

| Token | Hex | Intended use |
|---|---|---|
| `matte-950` | `#111315` | Deep dark surface where needed |
| `matte-900` | `#1C1D20` | Brand Matte Black; primary text and dark ink |
| `matte-800` | `#292C30` | Dark UI structure |
| `matte-700` | `#383C41` | Dark separators and elevated areas |

Matte Black should not be used as a full-width block merely to make a screen look dramatic. Reserve it for readable text, selected dark surfaces, and clear structural contrast.

### 3.5 Safety Orange family

| Token | Hex | Intended use |
|---|---|---|
| `orange-50` | `#FFF1E8` | Soft selected surface / accent tint |
| `orange-100` | `#FFE0D0` | Hover/pressed background tint in light theme |
| `orange-500` | `#FF5F00` | Exact brand Safety Orange |
| `orange-600` | `#E65300` | Pressed/darker solid accent if needed |
| `orange-700` | `#B84200` | Accessible orange text/focus/border on light surfaces |

Rules:
- Primary button background may use `orange-500` with `matte-900` text/icon. This pairing has sufficient contrast for ordinary text.
- Do **not** use white text on `#FF5F00`; the contrast is insufficient for normal text.
- Do not use `orange-500` as small text on a white/off-white surface. Use `orange-700` for text/icon emphasis on light surfaces.
- On dark surfaces, `orange-500` can be used for accent text/icons after testing the exact pair.
- Avoid orange glow, thick orange shadows, or large orange panels.

### 3.6 Supporting pastel palette

The pastel palette should be low-chroma, soft, and functional. Use one pastel semantic color only when its meaning is needed.

| Token | Light surface | Light foreground | Purpose |
|---|---|---|---|
| `pastel-sage` | `#E4EEE5` | `#345542` | Success, completed, available |
| `pastel-sand` | `#F6EEDB` | `#72551C` | Warning, pending attention |
| `pastel-rose` | `#F5E6E5` | `#7D3A36` | Error, danger, destructive state |
| `pastel-blue` | `#E7EEF5` | `#38566F` | Information, sync, neutral process state |
| `pastel-lavender` | `#EEEAF2` | `#5B4E68` | Neutral category, secondary context |
| `pastel-clay` | `#F1E9E1` | `#665144` | Optional warm category surface |

Rules:
- Pastel background must use a readable foreground token from the same row or another verified token.
- Do not use pale pastel text on a white surface.
- Do not assign pastel colors randomly to file extensions.
- Use a consistent semantic meaning across every platform.
- Use icon + label + optional tint; never color alone.

### 3.7 Light theme semantic tokens

| Token | Value | Role |
|---|---|---|
| `color.canvas` | `#F6F6F3` | Main application background |
| `color.surface` | `#FFFFFF` | Main content surface |
| `color.surface-subtle` | `#EFF0ED` | Secondary panel, sidebar sections |
| `color.surface-hover` | `#F0F1EF` | Hover surface |
| `color.surface-selected` | `#FFF1E8` | Selected item surface |
| `color.text-primary` | `#1C1D20` | Primary text |
| `color.text-secondary` | `#5A6068` | Secondary text |
| `color.text-muted` | `#68717A` | Muted but readable text |
| `color.text-disabled` | `#8A929B` | Disabled labels only; not for important information |
| `color.border-subtle` | `#E1E4E6` | Quiet separators |
| `color.border-strong` | `#8C959E` | Component boundary when a visible boundary is needed |
| `color.accent` | `#FF5F00` | Brand accent/fill |
| `color.accent-text` | `#B84200` | Accent text/icon on light background |
| `color.accent-foreground` | `#1C1D20` | Text/icon on Safety Orange fill |
| `color.focus-ring` | `#B84200` | Keyboard focus indicator |
| `color.danger` | `#7D3A36` | Destructive/error foreground |

### 3.8 Dark theme semantic tokens

| Token | Value | Role |
|---|---|---|
| `color.canvas` | `#17191C` | Main application background |
| `color.surface` | `#202327` | Main content surface |
| `color.surface-subtle` | `#292D32` | Secondary panel |
| `color.surface-elevated` | `#32373D` | Dialog/popover surface where elevation is needed |
| `color.surface-hover` | `#30353A` | Hover surface |
| `color.surface-selected` | `#3A2B23` | Muted orange-tinted selected surface |
| `color.text-primary` | `#F2F3F1` | Primary text |
| `color.text-secondary` | `#B9BEC4` | Secondary text |
| `color.text-muted` | `#9299A1` | Muted readable text |
| `color.text-disabled` | `#737B84` | Disabled labels only |
| `color.border-subtle` | `#383E45` | Quiet separators |
| `color.border-strong` | `#737B84` | Strong boundary |
| `color.accent` | `#FF5F00` | Brand accent |
| `color.accent-text` | `#FF7A2F` | Accent text/icon on dark background |
| `color.accent-foreground` | `#1C1D20` | Text/icon on Safety Orange fill |
| `color.focus-ring` | `#FF7A2F` | Keyboard focus indicator |
| `color.danger` | `#E5B6B3` | Destructive/error foreground |

### 3.9 Dark semantic surfaces

| State | Background | Foreground |
|---|---|---|
| Success | `#26332B` | `#B7D2BE` |
| Warning | `#382F20` | `#E5CD98` |
| Danger | `#3B2929` | `#E5B6B3` |
| Information | `#26313B` | `#B8CBDB` |
| Neutral | `#302C36` | `#D0C4D8` |

### 3.10 Color accessibility

Baseline:
- normal text: contrast ratio at least 4.5:1;
- large text: at least 3:1;
- meaningful control boundaries, focus indicators, and graphical state indicators: at least 3:1 against adjacent colors where required;
- do not rely on hue alone to communicate meaning;
- test final rendered colors on actual platform components; OS tinting, opacity, and compositing can change the resulting contrast.

Approved pairing guidance:
- Matte Black `#1C1D20` on Warm Chalk `#F6F6F3`: strong readable pair.
- Storm Grey `#5A6068` on Warm Chalk `#F6F6F3`: suitable for secondary text.
- Matte Black `#1C1D20` on Safety Orange `#FF5F00`: suitable for primary button labels.
- Safety Orange `#FF5F00` as text on light surface: do not use; use deeper `#B84200`.
- White text on Safety Orange: do not use for normal button labels.
- Pastel semantic surfaces: use their defined dark foreground token, not generic gray.

The exact palette still requires a contrast audit in the implemented UI, especially for disabled states, subtle borders, focus rings, and native control rendering.

## 4. Typography

### 4.1 Typeface strategy

Use native system typography first. Do not bundle a custom font unless there is a clear licensing, rendering, and cross-platform product decision.

| Platform | Primary UI typeface strategy |
|---|---|
| Windows | Segoe UI Variable / system UI font |
| Linux | System UI font provided by GNOME/desktop environment; allow GTK/Libadwaita defaults |
| Android | Roboto / system default |
| macOS | SF Pro / system default |
| Code and technical values | Platform system monospace |

A consistent semantic type scale matters more than forcing the exact same font file on all platforms.

### 4.2 Type scale

Values below are logical px/dp/pt guidelines. Native OS text scaling and user accessibility settings take precedence.

| Token | Desktop | Mobile | Usage |
|---|---:|---:|---|
| `type.display` | 30–32 | 28–30 | Rare main screen title; avoid oversized hero headings |
| `type.title-1` | 24 | 24 | Window/page title |
| `type.title-2` | 20 | 20 | Section heading |
| `type.title-3` | 17–18 | 18 | Panel/subsection heading |
| `type.body` | 14–15 | 16 | Standard UI content |
| `type.body-emphasis` | 14–15 | 16 | Emphasized row/label |
| `type.small` | 13 | 14 | Secondary information |
| `type.caption` | 12 | 12–13 | Timestamp, metadata caption |
| `type.mono` | 13–14 | 13–14 | File path, hash, code, technical IDs |

### 4.3 Typography rules

- Use sentence case for labels and headings.
- Avoid all caps except short technical labels where platform convention requires it.
- Use semibold for hierarchy; do not bold every label.
- Use regular weight for long reading and file metadata.
- Avoid very thin weights.
- Use tabular numerals for sizes, counts, durations, and columns where available.
- Align filename, metadata, and numeric columns consistently.
- Use ellipsis for truncated filenames and reveal the full value on focus/hover or in inspector.
- Keep body text comfortable for long sessions.
- Do not use font size or color as the only indicator of importance.

## 5. Layout system

### 5.1 Core desktop composition

The default desktop workspace uses three regions:

```text
+-----------------------------------------------------------------------+
| Native Title Bar / App Menu                                           |
+-----------------------------------------------------------------------+
| Toolbar: Back | Forward | Breadcrumb | Search | View | Actions        |
+-------------------+--------------------------------+------------------+
|                   | Tabs / Location Context        |                  |
| Sidebar           +--------------------------------+ Inspector        |
|                   |                                | (optional)       |
| Favorites         | Main File Workspace            |                  |
| Locations         |                                | Preview          |
| Workspaces        | List / Grid / Details / Compare | File details     |
| Tags               |                                | Tags             |
|                   |                                | Activity         |
+-------------------+--------------------------------+------------------+
| Status / Selection / Operation Progress                                |
+-----------------------------------------------------------------------+
```

Guidelines:
- Keep the sidebar visible on wide desktop layouts unless the user collapses it.
- Keep the inspector optional and user-toggleable.
- Main file content receives the largest area.
- Toolbar actions change based on selection and current provider capability.
- Show breadcrumb/location context clearly.
- Avoid stacking multiple unrelated toolbars.
- Keep current location and selection state visible.
- Use a status area for selection count, total size, and operation status when useful; do not overload it.

### 5.2 Desktop recommended dimensions

These are starting points, not fixed constraints:

| Region | Suggested width/height |
|---|---|
| Sidebar expanded | 224–256 px |
| Sidebar compact | 64–72 px |
| Inspector panel | 280–340 px |
| Top toolbar | 48–56 px |
| Tab strip | 36–44 px |
| Standard file row | 40–44 px |
| Compact file row | 34–36 px (opt-in desktop density only) |
| Dialog content max width | 560–720 px depending on task |

At narrow desktop widths, collapse the inspector before collapsing essential file navigation. Avoid making the file list unreadably narrow.

### 5.3 Responsive/adaptive behavior

Use adaptive layouts based on available window width, not device name alone.

Suggested starting classes:
- **Compact:** below 600 logical dp/px; single primary content column.
- **Medium:** 600–839; navigation rail/drawer and one main content region.
- **Expanded:** 840–1199; persistent navigation and main content; inspector is overlay or collapsible.
- **Wide:** 1200+; sidebar, main content, and optional inspector can coexist.

These thresholds are initial guidance. Native platform windowing and actual minimum widths take precedence.

### 5.4 Android layout

- Use a native app bar with current location/title and contextual actions.
- Use navigation drawer or rail depending on available width and platform conventions.
- Do not force desktop sidebar, tabs, or dual-pane into a narrow phone layout.
- On phones, use one file location at a time with clear back navigation.
- Use bottom navigation only for a small number of top-level destinations, not every file operation.
- On tablets/foldables, use a list-detail or split layout when width permits.
- Use native share sheet/intents for sharing and transfer where appropriate.
- Floating dropzone/clipboard concepts must obey Android OS restrictions.
- Ensure dialogs and bottom sheets do not obscure important navigation/context.

### 5.5 macOS layout

- Respect standard window controls, toolbar, menu bar, keyboard shortcuts, split view, and resizable window behavior.
- Allow sidebar and inspector to be shown/hidden where practical.
- Avoid web-app-like fixed side panels that ignore macOS window conventions.
- Support full-screen and multiple windows where useful.
- Preserve a comfortable information density for large displays.

### 5.6 Windows layout

- Use WinUI 3 patterns and Windows interaction conventions.
- Integrate standard title bar and navigation patterns without unnecessary custom chrome.
- Use command bar/toolbars for frequent actions and context menus for secondary actions.
- Support keyboard shortcuts and familiar file selection patterns.
- Avoid platform-inconsistent custom title bars unless they materially improve the experience.

### 5.7 Linux layout

- Follow GTK4/Libadwaita conventions.
- Respect system header bars, dialogs, popovers, shortcuts, and desktop portals.
- Do not impose Windows-specific chrome on Linux.
- Test GNOME and KDE where declared supported.
- Use application patterns that feel native to the supported desktop environment.

## 6. Spacing, density, and rhythm

### 6.1 Base spacing scale

Use a 4 px base unit, with 8 px and 12 px frequently used for rhythm.

| Token | Value |
|---|---:|
| `space-0` | 0 |
| `space-1` | 4 |
| `space-2` | 8 |
| `space-3` | 12 |
| `space-4` | 16 |
| `space-5` | 20 |
| `space-6` | 24 |
| `space-8` | 32 |
| `space-10` | 40 |
| `space-12` | 48 |
| `space-16` | 64 |

### 6.2 Density modes

Provide two desktop density modes if practical:

**Comfortable (default)**
- standard row height 40–44 px;
- generous hit areas;
- metadata readable without crowding;
- suitable for long sessions.

**Compact (optional)**
- row height 34–36 px;
- for users with dense directories and large monitors;
- never shrink text below readable type tokens;
- do not remove keyboard focus or selection cues.

Mobile uses touch-friendly sizing and does not inherit compact desktop density.

### 6.3 Layout spacing rules

- Group related controls with smaller gaps.
- Separate unrelated groups with larger gaps.
- Prefer whitespace over unnecessary separators.
- Use separators only where they clarify structure.
- Align icons, labels, inputs, and numeric values to consistent baselines.
- Avoid arbitrary spacing values outside the scale unless needed for optical alignment.

## 7. Shape, borders, and elevation

### 7.1 Corner radius

| Token | Value | Usage |
|---|---:|---|
| `radius-xs` | 4 px | Small chips/compact tags |
| `radius-sm` | 6 px | Inputs and small controls |
| `radius-md` | 8 px | Buttons, menus, toolbars, standard controls |
| `radius-lg` | 10 px | Panels, small cards, preview containers |
| `radius-xl` | 12 px | Dialogs and larger contained surfaces |
| `radius-full` | 999 px | Small badges/avatars only, not every control |

Avoid excessively rounded interfaces. Use native component shape where possible.

### 7.2 Borders

- Prefer 1 px borders for clear component boundaries.
- Use `border-subtle` for quiet panel divisions.
- Use `border-strong` only where an edge must be visible.
- Do not outline every nested region.
- Do not use orange borders as a default decoration.

### 7.3 Elevation and shadows

- Use native platform elevation/shadow behavior where practical.
- Most file workspace surfaces should rely on background and subtle border, not floating-card shadows.
- Dialogs and popovers may use a restrained shadow or native material treatment.
- Avoid multiple stacked shadows, colored glow, and neumorphism.
- In dark theme, distinguish elevation mainly through surface tone; do not rely on heavy shadow.

## 8. Iconography and imagery

### 8.1 Icon style

- Use a consistent line icon family and native platform symbols where appropriate.
- Standard stroke width: approximately 1.75–2 px at 24 px icon size.
- Common sizes: 16, 20, and 24 px.
- Use filled icons only for selected/active states or platform-native conventions.
- Align icons optically with text, not only mathematically.
- Icons must have accessible labels/tooltips when their meaning is not obvious.

### 8.2 File-type icons

- Prefer restrained monochrome icons for generic file/folder types.
- Specific file formats may use subtle pastel category tints only where useful.
- Do not use bright rainbow file icons.
- Do not rely on icon color to identify format; show extension/type text where useful.

### 8.3 Imagery

GRID is a utility application. Most screens should not need decorative illustrations or stock imagery.

Use imagery only for:
- empty states where an illustration genuinely clarifies the next action;
- onboarding where a diagram explains a workflow;
- previewing actual user content.

Avoid stock photos, generic AI-generated abstract blobs, robot/sparkle motifs, and large decorative illustrations.

## 9. Component standards

### 9.1 Buttons

| Type | Appearance | Usage |
|---|---|---|
| Primary | Safety Orange fill + Matte Black foreground | One primary action per dialog/decision region |
| Secondary | Neutral surface + Storm Grey/Matte text | Common alternate action |
| Tertiary/Ghost | Transparent or subtle hover | Toolbar and low-emphasis actions |
| Destructive | Muted Rose or platform destructive style | Delete, revoke, purge; label must be explicit |
| Icon button | Native control with clear hover/focus | Compact toolbar actions; accessible tooltip/label |

Rules:
- Avoid more than one primary button in a compact decision region.
- Primary action text should be a verb: “Move”, “Upload”, “Restore”, “Create folder”.
- Do not use Safety Orange fill for every action.
- Destructive actions should not use the primary orange style by default.
- Avoid icon-only buttons without accessible names.
- Respect native disabled and pressed states.

### 9.2 Inputs and search

- Search field should be clearly discoverable in desktop toolbar or primary navigation region.
- Distinguish global search from current-folder search.
- Support clear/search affordances.
- Do not make input backgrounds heavily colored.
- Use placeholder text as a hint, never as the only label.
- Show validation near the field and preserve user input after recoverable errors.
- File path inputs should use monospace only when this materially improves scanning.

### 9.3 Navigation sidebar

Suggested sections:
- **Favorites**
- **Locations**
- **Workspaces**
- **Tags**
- **Connected storage** (only when connectors exist)

Rules:
- Keep no more than two visible hierarchy levels unless the content model strongly requires more.
- Use succinct labels.
- Avoid a wall of icon-only destinations.
- Highlight current location with a soft neutral/orange tint and a clear leading indicator.
- Do not color every navigation icon differently.
- Allow collapse/expand and preserve user preference where practical.

### 9.4 File list and table

Default file browsing view should be list/details, not a card grid.

Recommended columns:
- Name;
- Type;
- Size;
- Modified.

Optional columns through column chooser:
- Created;
- Tags;
- Location/provider;
- Hash status;
- Sync state;
- Owner/availability where applicable.

Rules:
- File name is the primary label.
- Use tabular numerals for size and date columns.
- Align numeric values consistently.
- Sort state must be visible and accessible.
- Use alternating row colors sparingly; prefer hover/selection states.
- Selected row uses subtle `surface-selected`, a strong text/icon state, and an additional non-color indicator.
- Context menu actions must reflect current provider capabilities.
- Use virtualized lists for large directories.
- Preserve column width/order preferences where practical.

### 9.5 File inspector

- Open as optional right-side panel on desktop.
- Show summary first: name, type, size, modified, location.
- Organize metadata into clear sections.
- Use monospace for hashes and technical identifiers.
- Hide unavailable fields rather than showing fabricated values.
- Distinguish filesystem metadata from GRID metadata.
- Avoid turning every property into a separate card.

### 9.6 Dialogs and sheets

Use dialogs for focused decisions, not as a replacement for page structure.

Dialog anatomy:
1. concise title;
2. one-sentence consequence/context;
3. relevant details and options;
4. primary/secondary actions;
5. explicit destructive warning when applicable.

Examples:
- Move files: show destination and conflict policy.
- Delete: distinguish trash from permanent deletion.
- Expire files: show date, retention/grace period, and outcome.
- Upload: show destination, size, and sync/share scope.

Avoid giant multi-step dialogs for simple tasks. On mobile, use native sheets/dialog patterns suitable for touch.

### 9.7 Toasts, notifications, and progress

- Use short, specific messages.
- Toasts confirm lightweight results; important errors must remain visible until understood.
- Long operations show progress in a persistent operation area or task panel.
- Show completed, failed, skipped, and cancelled counts for batch tasks.
- Provide a way to inspect details.
- Do not use animated shimmer as a permanent status.
- Do not report “Completed” when integrity verification is still pending.

### 9.8 Badges and status labels

- Use small, subdued badges.
- Keep semantic meaning stable: success, warning, danger, information, neutral.
- Pair status with text/icon.
- Avoid using colorful badges as decoration or for every file extension.
- Do not use excessive uppercase.

## 10. Interaction patterns

### 10.1 Selection

- Single click/tap selects.
- Double click or platform-native activation opens on desktop.
- Long press/context action may open context menu on mobile.
- Multi-select follows native keyboard and touch conventions.
- Selection state must be visible without relying only on orange.
- Toolbar actions update based on selection count and capability.

### 10.2 Drag and drop

- Use when it is a discoverable and safe interaction.
- Display clear drop target feedback.
- Distinguish move from copy according to platform conventions and modifier keys.
- Confirm ambiguous cross-provider behavior.
- Do not silently move files when the user expects copy.
- Provide a keyboard-accessible alternative.

### 10.3 Keyboard shortcuts

Use familiar platform conventions and document them in help/menus. Avoid overriding OS-reserved shortcuts without a strong reason.

Core desktop actions should support:
- navigation back/forward;
- focus search;
- refresh/reconcile;
- select all;
- copy/cut/paste;
- rename;
- delete to trash;
- new folder;
- open inspector;
- switch tabs;
- focus sidebar/main pane.

### 10.4 Multi-file operations

Before execution:
- show number of selected items;
- show target location;
- show potential name conflicts;
- show estimated total size when known;
- clearly distinguish reversible and irreversible actions.

During execution:
- show progress;
- allow cancellation where possible;
- keep UI responsive.

After execution:
- show completed/failed/skipped items;
- provide action to inspect errors;
- offer undo only when it is genuinely supported.

### 10.5 Empty states

Empty states should explain:
- what the user is looking at;
- why it is empty or unavailable;
- one useful next action.

Do not fill empty states with decorative illustration and vague slogans.

## 11. Motion and feedback

- Prefer short, subtle transitions.
- Suggested duration: 120–180 ms for small UI state changes; 180–240 ms for panel transitions when native convention supports it.
- Avoid spring/bounce animation unless native platform behavior calls for it.
- Do not animate large surfaces without user benefit.
- Respect OS reduced-motion/accessibility preferences.
- Do not use constant pulsing, glow, shimmer, or particles.
- Progress animation should correspond to actual operation state.
- Avoid transitions that delay access to frequent file actions.

## 12. Accessibility

Target WCAG 2.2 AA where the interface technology makes it applicable, alongside native platform accessibility guidance.

Requirements:
- minimum contrast for normal text: 4.5:1;
- minimum contrast for large text: 3:1;
- meaningful non-text controls/indicators: 3:1 against adjacent colors where required;
- do not use color as the only signal;
- all icon-only controls have accessible labels;
- keyboard navigation for desktop;
- visible focus indicator;
- screen-reader names/roles/states;
- scalable text and OS font-size settings;
- touch-friendly target sizes;
- no information hidden only on hover;
- dialogs maintain focus and return focus on close;
- motion respects reduced-motion preference;
- errors are announced and understandable.

Minimum target guidance:
- Android touch targets: aim for 48 dp or the platform standard.
- Desktop pointer controls: maintain comfortable hit areas, generally 32–40 logical px for common controls, with larger targets for primary touch-capable surfaces.
- On touch-enabled desktop/tablet layouts, increase target size appropriately.

## 13. Theming and platform adaptation

### 13.1 Supported themes

- Light theme.
- Dark theme.
- Follow System (default unless product owner decides otherwise).

Theme preference may be per device. Do not sync theme preference automatically unless there is a clear user need.

### 13.2 Platform-native implementation

This design system defines brand and behavior tokens, not a mandate to render identical controls on every OS.

- Windows: map tokens to WinUI 3 resource dictionaries and use Fluent interaction patterns.
- Linux: map tokens into GTK4/Libadwaita style resources and respect desktop theme conventions.
- Android: map tokens into Compose/Material 3 color and typography schemes while adapting navigation to window size and Android UX.
- macOS: map tokens into SwiftUI/AppKit semantic colors and preserve standard toolbar, sidebar, menu, and window behavior.

Native OS accessibility settings and system controls take precedence where applicable. Do not build a web-style universal chrome layer that feels foreign on each platform.

### 13.3 High contrast and system overrides

- Support OS high-contrast/accessibility modes.
- Do not lock users into brand colors when OS contrast settings override them.
- Test text, borders, selected rows, focus, and semantic indicators under those modes.
- Respect system text scaling.

## 14. Design tokens for implementation

These are semantic token names. Each native application should map them to the platform's token/resource system rather than relying on scattered hardcoded values.

### 14.1 CSS reference tokens

```css
:root {
  /* Brand */
  --grid-storm: #5A6068;
  --grid-matte: #1C1D20;
  --grid-orange: #FF5F00;

  /* Storm family */
  --storm-50: #F4F5F5;
  --storm-100: #E8EAEC;
  --storm-200: #D4D8DC;
  --storm-300: #BBC1C7;
  --storm-400: #8A929B;
  --storm-500: #5A6068;
  --storm-600: #484F57;
  --storm-700: #383E45;
  --storm-800: #2A2F35;

  /* Matte family */
  --matte-950: #111315;
  --matte-900: #1C1D20;
  --matte-800: #292C30;
  --matte-700: #383C41;

  /* Safety Orange */
  --orange-50: #FFF1E8;
  --orange-100: #FFE0D0;
  --orange-500: #FF5F00;
  --orange-600: #E65300;
  --orange-700: #B84200;

  /* Light theme semantic */
  --color-canvas: #F6F6F3;
  --color-surface: #FFFFFF;
  --color-surface-subtle: #EFF0ED;
  --color-surface-hover: #F0F1EF;
  --color-surface-selected: #FFF1E8;
  --color-text-primary: #1C1D20;
  --color-text-secondary: #5A6068;
  --color-text-muted: #68717A;
  --color-border-subtle: #E1E4E6;
  --color-border-strong: #8C959E;
  --color-accent: #FF5F00;
  --color-accent-text: #B84200;
  --color-accent-foreground: #1C1D20;
  --color-focus-ring: #B84200;

  /* Pastel semantic */
  --color-success-bg: #E4EEE5;
  --color-success-fg: #345542;
  --color-warning-bg: #F6EEDB;
  --color-warning-fg: #72551C;
  --color-danger-bg: #F5E6E5;
  --color-danger-fg: #7D3A36;
  --color-info-bg: #E7EEF5;
  --color-info-fg: #38566F;
  --color-neutral-bg: #EEEAF2;
  --color-neutral-fg: #5B4E68;

  /* Layout */
  --space-1: 4px;
  --space-2: 8px;
  --space-3: 12px;
  --space-4: 16px;
  --space-5: 20px;
  --space-6: 24px;
  --space-8: 32px;
  --radius-sm: 6px;
  --radius-md: 8px;
  --radius-lg: 10px;
  --radius-xl: 12px;
}

[data-theme="dark"] {
  --color-canvas: #17191C;
  --color-surface: #202327;
  --color-surface-subtle: #292D32;
  --color-surface-elevated: #32373D;
  --color-surface-hover: #30353A;
  --color-surface-selected: #3A2B23;
  --color-text-primary: #F2F3F1;
  --color-text-secondary: #B9BEC4;
  --color-text-muted: #9299A1;
  --color-border-subtle: #383E45;
  --color-border-strong: #737B84;
  --color-accent: #FF5F00;
  --color-accent-text: #FF7A2F;
  --color-accent-foreground: #1C1D20;
  --color-focus-ring: #FF7A2F;

  --color-success-bg: #26332B;
  --color-success-fg: #B7D2BE;
  --color-warning-bg: #382F20;
  --color-warning-fg: #E5CD98;
  --color-danger-bg: #3B2929;
  --color-danger-fg: #E5B6B3;
  --color-info-bg: #26313B;
  --color-info-fg: #B8CBDB;
  --color-neutral-bg: #302C36;
  --color-neutral-fg: #D0C4D8;
}
```

### 14.2 Token usage rules

- Prefer semantic tokens such as `color.text-primary` over direct hex values.
- Do not hardcode palette values inside many component definitions.
- Components use roles: background, foreground, border, focus, selected, disabled, danger, success, warning, info.
- Token changes must be reviewed across both light and dark themes.
- If an OS-native component requires a platform-specific mapping, document the mapping instead of silently changing the brand token.
- Avoid opacity-based text colors as the only contrast strategy; use explicit semantic colors.

## 15. Screen patterns and recommended hierarchy

### 15.1 Home / file workspace

Primary hierarchy:
1. Current location/title.
2. Primary toolbar actions and search.
3. File list/grid.
4. Optional sidebar and inspector.
5. Status/operation feedback.

Do not add an oversized welcome hero if the user is already inside a folder.

### 15.2 Search results

- Show query context and selected search scope.
- Keep filters compact and visible.
- Show filename and location clearly.
- Highlight query match subtly; do not use neon highlight.
- Provide a clear way to return to the source location.

### 15.3 Duplicate review

- Distinguish exact duplicate from likely visual similarity.
- Show file path, size, modified date, and hash confidence where appropriate.
- Use comparison layout for reviewing candidates.
- Never select or delete files automatically.
- Place destructive actions away from the primary review action.

### 15.4 File preview

- Prioritize content area.
- Keep actions in a compact toolbar.
- Inspector/metadata is optional.
- Do not frame every preview in a separate floating card.
- Clearly identify preview-only/unsupported limitations.
- Keep source file unchanged by default.

### 15.5 Automation builder

- Use a readable trigger → condition → action flow.
- Avoid node spaghetti or over-engineered canvas for simple rules.
- Show permission scope and dry-run result.
- Use clear natural language labels and compact structured controls.
- Highlight destructive/cloud actions with explicit warnings and consent.

### 15.6 GRID Private Cloud and sync

- Clearly distinguish local-only, selected for sync, syncing, current, paused, conflict, and unavailable.
- Use text + icon + restrained semantic color.
- Make sync scope visible and editable.
- Do not show a misleading “cloud backup complete” state before integrity and completion verification.

## 16. AI agent instructions

This section is normative. AI agents generating GRID interfaces must follow these instructions.

### 16.1 Before writing UI code

1. Read this file and the relevant SRS requirements.
2. Identify the target platform (Windows, Linux, Android, or macOS).
3. Identify the screen type and primary user task.
4. Reuse existing components and tokens from the project.
5. Check platform conventions and accessibility needs.
6. Confirm whether the feature is P0, P1, P2, or P3.
7. Preserve existing information architecture unless the task explicitly asks to change it.

### 16.2 Required output quality

Every generated screen/component must:
- use the approved color tokens;
- provide light/dark theme mapping;
- use native platform fonts and controls where appropriate;
- have clear hierarchy and spacing;
- handle empty, loading, error, disabled, selected, and focus states as relevant;
- support keyboard/screen reader/touch interaction as appropriate;
- avoid unnecessary decoration;
- use realistic file-management content and labels;
- preserve data safety and permission semantics;
- provide responsive/adaptive behavior for available window size.

### 16.3 Prohibited visual shortcuts

Do not:
- invent extra brand colors without adding them to this system;
- use neon or fluorescent colors;
- apply gradients by default;
- turn every section into a card;
- add glassmorphism or blur without explicit design approval;
- add random abstract shapes, blobs, particles, or sparkles;
- use emoji instead of icons;
- use white text on Safety Orange `#FF5F00`;
- create oversized empty hero sections for utility screens;
- replace a functional file table with oversized cards without a use-case reason;
- reduce row height or font size until information becomes difficult to scan;
- hide essential actions inside hover-only controls;
- use color alone to communicate selection, warning, error, or sync state;
- imitate a competitor's proprietary UI pixel-for-pixel.

### 16.4 Required implementation response

When an AI agent implements a screen, it should report:
- target platform;
- SRS requirement IDs served;
- components created/reused;
- tokens used;
- responsive/adaptive behavior;
- accessibility and state handling;
- any design-system exception and reason.

### 16.5 Design system change control

An AI agent must not change:
- primary brand hex colors;
- 60/20/10/10 identity allocation;
- semantic pastel meanings;
- type scale;
- spacing/radius scale;
- navigation information architecture;

unless the task explicitly requests a design-system revision or the developer/product owner approves the exception.

## 17. Design QA checklist

Before approving a UI, verify:

### Brand and color
- [ ] Storm Grey, Matte Black, and Safety Orange are used according to their defined roles.
- [ ] Orange is an accent, not a blanket surface color.
- [ ] Supporting colors are muted pastel tones.
- [ ] No neon, fluorescent, or cyberpunk colors are present.
- [ ] Text contrast is checked in light and dark themes.
- [ ] Status meaning is not conveyed by color alone.

### Layout and usability
- [ ] The primary task is visually obvious.
- [ ] Main file content receives the largest usable area.
- [ ] Sidebar and inspector do not crowd the workspace.
- [ ] Actions are discoverable and not hidden only on hover.
- [ ] Density is comfortable for extended usage.
- [ ] Empty, loading, permission, error, and selected states are designed.
- [ ] Responsive/adaptive behavior is defined.

### Native platform
- [ ] Target OS conventions are followed.
- [ ] Native typography and interaction patterns are respected.
- [ ] Keyboard, touch, and screen-reader needs are handled.
- [ ] Window resize and system theme behavior are tested.

### Craft and anti-AI-slop
- [ ] No unnecessary cards, gradients, glass effects, glow, or decorative blobs.
- [ ] Alignment, spacing, icon sizes, and typography are consistent.
- [ ] Components have clear purpose and hierarchy.
- [ ] The screen looks like a serious file-management product, not a generic generated dashboard.
- [ ] All content and labels are realistic and concise.

## 18. Reference guidance

This design system draws on platform and accessibility guidance, while maintaining GRID's own brand and information architecture:

- Microsoft Fluent 2 color guidance: neutral surfaces establish hierarchy; semantic colors should communicate state rather than decoration. citeturn998542search0
- Microsoft Fluent 2 layout guidance: spacing, hierarchy, adaptive layouts, and touch target sizing. citeturn998542search1
- Microsoft Fluent 2 typography guidance: native system typography and text contrast. citeturn998542search3
- Apple Human Interface Guidelines for macOS: leverage large displays, comfortable information density, resizable windows, menu bar, and keyboard shortcuts. citeturn998542search2
- Apple sidebar guidance: sidebars support top-level navigation; keep hierarchy shallow and labels concise. citeturn998542search4
- GNOME Human Interface Guidelines for GTK4/Libadwaita applications. citeturn998542search5
- Android adaptive layout guidance: adapt layout to window size class instead of forcing one fixed layout. citeturn998542search9
- W3C WCAG 2.2 contrast guidance: normal text 4.5:1, large text 3:1, and meaningful non-text controls/graphics require adequate contrast. citeturn939420search0turn939420search1

These references guide platform adaptation; they do not require GRID to copy the exact appearance of any referenced product.

---

## Appendix A — Quick visual recipe for new screens

1. Start with `color.canvas`.
2. Place the primary working content on `color.surface`.
3. Use sidebar/secondary areas with `color.surface-subtle`.
4. Set primary text to `color.text-primary`, secondary labels to `color.text-secondary`.
5. Use `color.accent` for the single primary action or one important active state.
6. Use pastel semantic surfaces only for meaningful status/context.
7. Use spacing tokens and one consistent alignment grid.
8. Prefer a list/table for file collections; use cards only when the content is genuinely object/summary-oriented.
9. Add an optional inspector rather than crowding the main file list.
10. Test selection, focus, hover, disabled, error, empty, loading, and dark theme states.

## Appendix B — Approved visual vocabulary

**Use:** calm, precise, neutral, warm, muted, structured, editorial, native, compact-but-readable, functional, polished.

**Avoid:** neon, futuristic glow, cyberpunk, glassy, holographic, playful gradients, floating card stacks, AI dashboard, magic, sparkle, noisy, oversaturated, decorative.

## Appendix C — Future tokens requiring review

The following should not be added casually. Add them only through a documented design-system update:
- additional file-type category colors;
- custom brand secondary accent;
- chart/data visualization palette;
- high-contrast theme overrides;
- organization-specific tenant themes;
- color-blind-safe category palette.
