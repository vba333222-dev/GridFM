---
paths:
  - "**/ui/**"
  - "**/views/**"
  - "**/screens/**"
  - "**/components/**"
  - "**/*.xaml"
  - "**/*.swift"
  - "**/*.kt"
  - "**/*.tsx"
  - "**/*.qml"
  - "**/*_ui.rs"
---

# GRID UI/UX Development Rule

When creating, modifying, or reviewing UI:

1. Read the relevant sections of:
   `docs/design/design-system.md`

2. Consult relevant requirements in:
   `docs/product/SRS.md`

3. Consult:
   `docs/development/Platform-Support-Matrix.md`

4. Treat design-system.md as the authoritative source for:
   - Brand identity and color tokens.
   - Typography and spacing.
   - Layout and component standards.
   - Interaction and motion.
   - Accessibility.
   - Light/dark themes.
   - Native platform adaptation.

5. Do not invent alternative design tokens or duplicate the design system.

6. Preserve native interaction conventions for the target OS.

7. Implement relevant loading, empty, error, disabled,
   selected, focus, and permission states.

8. Follow the Design QA checklist in Section 17.

9. If requirements conflict with the design system,
   report the conflict instead of silently changing the design.

Load only the relevant design-system sections for the current task.
