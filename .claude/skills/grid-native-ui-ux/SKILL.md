---
name: grid-native-ui-ux
description: Use when planning, implementing, reviewing, or polishing GRID native screens, components, navigation, visual design, accessibility, interaction states, or user-facing UI copy. Follow the existing GRID Design System; do not invent a new visual direction.
---

# GRID Native UI/UX Engineering

Build a coherent, polished, native-feeling GRID interface. The goal is a professional file-management utility, not a generic dashboard or visual showcase.

## 1. Required Context

Read only relevant sections:

- `AGENTS.md` — especially the English-only application language policy.
- `.claude/rules/ui-ux.md` — existing path-scoped rule.
- `docs/design/design-system.md` — authoritative visual/interaction baseline.
- `docs/product/SRS.md` and `docs/product/MVP-Scope.md` — requirements and priority.
- `docs/development/Platform-Support-Matrix.md` — platform behavior.
- `docs/development/Testing-Strategy.md` — accessibility and UX verification.

Read relevant screen-pattern, component, state, platform, and Design QA sections. Do not reload the full Design System when relevant sections are already available and unchanged.

## 2. Authority and Change Control

- `docs/design/design-system.md` is the visual source of truth.
- Its current status is `Proposed visual and interaction baseline`; use it as the working baseline, but do not silently change its primary tokens or rules.
- Preserve the brand palette, 60/20/10/10 identity allocation, semantic pastel meanings, type scale, spacing/radius scale, and information architecture unless the user approves a design-system revision.
- If SRS, platform behavior, and Design System conflict, report the precise conflict and propose a resolution.
- Do not create a second design system, duplicate token catalogue, or arbitrary one-off visual rules.

## 3. GRID Visual Direction

The direction is **Modern Utility Workspace**. GRID should feel confident, precise, practical, refined, calm, and technical without being intimidating. Prioritize files, folders, metadata, locations, operations, and status clarity.

Preserve the brand anchors:

- Storm Grey: `#5A6068`
- Matte Black: `#1C1D20`
- Safety Orange: `#FF5F00`
- Muted pastel support palette as defined in the Design System.

Use semantic tokens and native resource mechanisms rather than scattering hard-coded colors. Orange is a deliberate accent, not a blanket surface or universal status color. Follow documented orange/foreground pairings; do not use white text on `#FF5F00`.

## 4. Anti-AI-Slop Craft Rules

Avoid:

- decorative gradient meshes, aurora backgrounds, neon, glow, particles, sparkles, or cyberpunk effects;
- glassmorphism or blur as a default treatment;
- oversized hero headings or empty marketing sections inside utility workflows;
- large cards for every content group;
- repeated floating panels and stacked shadows;
- excessive rounded pills or oversized controls without platform justification;
- rainbow file icons or decorative emoji;
- gratuitous animation, permanent shimmer, pulsing, or fake progress;
- arbitrary statistics, sample data, placeholder controls, or unimplemented features.

Visual quality comes from alignment, proportion, spacing, typography, contrast, consistent iconography, meaningful hierarchy, and precise interaction details. Do not copy another product's proprietary interface pixel-for-pixel.

## 5. Native-First Platform Adaptation

GRID shares a brand system, not one identical layout on every OS.

- **Windows:** C# / WinUI 3 and Windows interaction conventions; respect title bars, menus, keyboard behavior, focus, dialogs, and resizing.
- **Linux:** GTK4 / Libadwaita and appropriate GIO/GLib/desktop portal behavior; do not impose Windows chrome.
- **Android:** Kotlin / Jetpack Compose, SAF, native back/navigation behavior, touch targets, system bars, and adaptive layouts. Do not compress a desktop sidebar, tabs, or dual-pane onto a phone.
- **macOS:** SwiftUI/AppKit conventions, standard window controls, toolbar/menu behavior, keyboard shortcuts, split views, and resizable windows.

Do not simulate native controls without a concrete requirement. Preserve accessibility APIs. A shared token may map to different native controls on each platform.

## 6. Information Architecture and Layout

Design around actual workflows: locate, navigate, select, inspect, compare, organize, copy, move, rename, preview, and review results.

- Keep current location and selection clear.
- Give main file content the largest usable area.
- Use the sidebar for meaningful top-level destinations.
- Keep the inspector optional and avoid crowding the workspace.
- Prefer list/details for ordinary file collections; use grids when visual content benefits from them.
- Use progressive disclosure for infrequent actions.
- Adapt to available window size, not device labels alone.
- Do not add panels, cards, toolbars, or navigation destinations only for visual completeness.
- Preserve selection, scroll position, active pane/tab, and location after operations where practical.

Follow the Design System's spacing, density, row-height, radius, border, elevation, typography, and icon guidance. Do not invent new scales.

## 7. Interaction and State Completeness

Implement applicable states: default, hover (where supported), focus-visible, pressed, selected, disabled, loading/busy, empty/no results, error/invalid, permission required/revoked, offline/unavailable, partial success, and cancelled.

For file operations:
- show source, destination, affected count, conflicts, and estimated size where available;
- distinguish copy from move;
- never silently overwrite;
- communicate per-item success, failure, and skipped results;
- show truthful progress and cancellation behavior;
- offer undo only when the underlying operation can genuinely be reversed;
- do not show completion before the operation and required verification finish.

Do not create dead buttons, fake controls, hidden destructive behavior, or state changes without meaningful feedback.

## 8. English UI Copy and Content Design

GRID MVP is English-only. GRID-owned strings must use natural, concise, professional English: navigation, menus, buttons, dialogs, settings, onboarding, empty/loading/error/permission states, progress, notifications, accessibility labels, and tooltips.

Writing rules:

- Use specific, action-oriented labels and sentence case.
- Explain what happened, what was affected, and what the user can do next.
- Avoid canned phrases such as “Oops!”, “You're all set!”, “Unlock the magic”, “Sit back and relax”, or vague “Something went wrong” when the cause is known.
- Do not put marketing slogans in routine utility workflows.
- Do not invent success messages, progress percentages, metadata, or unsupported capabilities.
- Do not expose stack traces, internal IDs, or raw technical errors to ordinary users.
- Preserve user-provided filenames, paths, tags, and file contents exactly; never translate user data.
- Keep application strings outside domain logic. Use stable resource keys and each platform's native resource mechanism.
- OS-owned permission dialogs, pickers, and prompts may follow the OS language; GRID-owned text remains English.

Tone examples (not universal canned strings):

- `Unable to move the selected files.`
- `Permission denied. Choose another location or review folder access.`
- `Some files were not copied. Review the results before retrying.`
- `This folder is empty.`
- `The file changed after it was indexed. Refresh the item before continuing.`

Always reflect the actual operation/error state.

## 9. Accessibility and Usability

Follow the Design System and native accessibility guidance:

- normal text contrast at least 4.5:1; large text at least 3:1;
- meaningful control boundaries/graphics at least 3:1 where applicable;
- never use color as the only status or selection signal;
- provide accessible names, roles, states, and announcements;
- support keyboard navigation and visible focus on desktop;
- preserve focus on dialog open/close and after operations;
- respect text scaling, reduced motion, and high-contrast modes;
- use touch-friendly targets (Design System target: 48 dp on Android);
- do not hide essential information/actions only on hover;
- ensure errors and progress are understandable to assistive technology.

Do not claim WCAG compliance based only on code inspection. Record actual checks and limitations.

## 10. Visual QA and Evidence

A screen is not complete merely because it compiles.

When tooling and target environment permit:
1. Build and run the target screen.
2. Inspect an actual screenshot at realistic window/device dimensions.
3. Check light and dark themes.
4. Check narrow and wide layouts where supported.
5. Inspect typography, alignment, row density, clipping, contrast, focus/selection, and hierarchy.
6. Exercise real interactions.
7. Run available UI/accessibility tests.

Use Design System Section 17. Validate each platform independently; one platform's screenshot does not prove native quality on the others. Never claim visual QA passed unless rendered UI was inspected. State when visual validation remains outstanding.

## 11. Efficient Workflow

For a non-trivial screen: identify platform, user task, SRS IDs, and MVP priority; inspect existing components and relevant Design System sections; identify reusable/native controls; state hierarchy and key states briefly; implement a small coherent slice; verify behavior and rendering; report requirements, components, tokens, states, accessibility checks, tests, and limitations.

Do not redesign unrelated screens, introduce a component system for a one-off element, or run duplicate visual agents without a clear independent review purpose.

## 12. Definition of Done

A UI task is complete only when it follows GRID and native conventions; supports the actual workflow; handles relevant interaction/failure states; uses accurate English-only GRID copy; preserves user data; checks accessibility/adaptive behavior; records rendered visual evidence or its absence; reports actual test results; and introduces no unrelated decorative redesign.
