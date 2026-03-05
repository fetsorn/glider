# ADR 0003: XDG Data Separation

## Status

Accepted

## Context

The tool (scripts, integration templates, docs) is general-purpose and publishable. Personal data (identity, chat exports, registry, search database) is private and user-specific. These need to live in different places. The user already uses XDG conventions and symlinks for some tools.

## Decision

**Three-way split using XDG Base Directory Specification:**

| What | Where | Version controlled? |
|---|---|---|
| Tool code, integration templates, docs | This repo | Yes, public |
| Personal data + glider-managed files | `$XDG_DATA_HOME/glider/` (default `~/.local/share/glider/`) | Yes, private |
| User preferences | `$XDG_CONFIG_HOME/glider/config.json` | Optional |

Data directory contains: `identity.md`, `prompt.md`, `sources.json`, `conversations.json`, `search.db`.

Both `sources.json` (source paths) and `conversations.json` (conversation tracking) are managed by glider commands, not hand-edited by users — so they live in data, not config. Config (`config.json`) holds user preferences (search limits, snippet length, etc.) and is absent by default.

XDG data directories and seed files are created by `glider init`, not manually by the user.

## Alternatives considered

- **Everything in one repo**: Simpler but mixes public tool with private data. Can't publish without scrubbing.
- **Config-only separation** (code + config in repo, data in XDG): Overcomplicates the split. Identity and behavior rules are data, not config.
- **Symlinks from repo to XDG**: Considered but unnecessary indirection. The script reads XDG directly.

## Consequences

- Tool is immediately publishable — no personal data in repo
- Data location is standard and discoverable by any future tooling
- Rewriting the tool in another language is straightforward — data format is the contract, not the implementation
- User manages one XDG directory for all personal context
