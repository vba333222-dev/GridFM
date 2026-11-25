# GRID Custom Skills

Three project-specific Claude Code skills. They are intended to load only when their domain is relevant.

| Skill | Use for |
|---|---|
| `grid-database-engineering` | SQLite schema, migrations, durable metadata, integrity, persistence, and recovery |
| `grid-native-ui-ux` | Native UI, GRID Design System, accessibility, visual craft, and English UI copy |
| `grid-security-filesystem` | File providers, permissions, file operations, archive/parser safety, FFI, and crypto boundaries |

## Install

Extract this ZIP into the GRID repository root, preserving hidden directories:

```bash
unzip -n ~/Downloads/GRID_Custom_Skills.zip -d ~/Documents/Project/GridFM
```

Expected structure:

```text
.claude/skills/
├── grid-database-engineering/SKILL.md
├── grid-native-ui-ux/SKILL.md
└── grid-security-filesystem/SKILL.md
```

## Use

Claude Code can select skills from their descriptions when relevant. You may also invoke one explicitly:

```text
/grid-database-engineering
/grid-native-ui-ux
/grid-security-filesystem
```

Use one relevant skill per task where possible. Do not invoke all three for every change.

## Design

- Skills refer to the existing project documentation rather than copying entire documents into the skill files.
- They preserve Proposed/Accepted ADR status and require verification before relying on a proposed decision.
- They require focused tests and honest reporting.
- They add no MCP server or global dependency.
- They do not modify product source code or make architecture decisions.
