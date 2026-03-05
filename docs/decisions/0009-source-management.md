# ADR 0009: Source Management — Explicit Type and Path

## Status

Accepted

## Context

Glider needs to read conversation exports from multiple platforms. Each platform has a different format (Claude Web JSON, Claude Code JSONL, ChatGPT JSON, plain markdown). Auto-detecting the format from a zip or folder is fragile — platforms could have overlapping structures and future formats are unknown. We also need to decide where exports live and how glider finds them.

## Decision

**Sources are explicit: type + path.** The user tells glider what something is and where it is.

```bash
glider add claude-web ~/Downloads/export.zip
glider add markdown ~/notes/reflections.md
```

All sources are stored in `$XDG_DATA_HOME/glider/sources.json` as a flat list:

```json
{
  "sources": [
    {"type": "claude-code", "path": "~/.claude/projects"},
    {"type": "claude-web", "path": "~/Downloads/export.zip"}
  ]
}
```

Sources get into sources.json through three equivalent paths:
- `glider init` — detects installed CLIs, adds their known source paths
- `glider init <cli>` — adds CLI-specific source paths
- `glider add <type> <path>` — user adds manually

All sources are treated identically regardless of how they were added. There is no distinction between "auto-discovered" and "user-added" in sources.json.

Files stay where they are — glider reads them in place, never copies or moves. Both zip files and unzipped folders are supported for formats that come as zip exports.

## Alternatives considered

- **Auto-detect format**: Glider guesses the type from file contents. Fragile, especially as new formats are added. Explicit type is one word of extra effort for zero ambiguity.
- **Canonical sources directory**: All exports must be copied/moved to `~/.local/share/glider/sources/`. Creates duplication, forces a file organization scheme on the user.
- **Two tiers of sources** (auto-discovered vs user-added): Adds complexity for no user benefit. Everything is just a config entry.
- **Type subdirectories for auto-discovery**: `sources/claude-web/`, `sources/markdown/` etc. Scope creep — imposes a directory structure convention.

## Consequences

- Each source type maps to exactly one parser — no ambiguity, no heuristics
- Adding a new format means adding a new type keyword and parser
- User keeps full control of where their files live
- sources.json is the single source of truth for what glider reads
- Missing source paths produce a warning on stderr (during `discover` and `index`), never an error — user flow is not broken
- `glider search` reads only the database, never touches source paths — missing sources don't affect search
- `glider add` is familiar (git add, pijul add) — low cognitive overhead
