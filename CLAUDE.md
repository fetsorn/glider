# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Purpose

Glider is a memory layer for AI CLI tools. It gives them persistent identity and searchable conversation history across multiple contexts — Claude Web, Claude Code, Perplexity, ChatGPT, manual writings, and any future source.

Glider manages data and integrations. It never wraps or launches AI tools.

**Status: alpha** — CLI interface and data formats may change.

## What Lives Here

- `src/` — Rust CLI implementation (single binary, built with Cargo)
- `integrations/` — prompt template and per-CLI integration templates (skill files). Kept in version control for editing, embedded in the binary at compile time via `include_str!`.
- `docs/decisions/` — Architecture Decision Records (MADR format)
- `plans/` — implementation plans

## What Does NOT Live Here

- Personal data — lives in `$XDG_DATA_HOME/glider/`
- User preferences — lives in `$XDG_CONFIG_HOME/glider/config.json` (optional)
- Installed integrations (e.g. `~/.claude/skills/search-chats/`) — copied there by `glider init`

## Data files (`$XDG_DATA_HOME/glider/`)

- `identity.md` — who you are, manually maintained
- `prompt.md` — system prompt loaded by opted-in sessions
- `sources.json` — source paths, managed by `glider add` / `glider init`
- `conversations.json` — conversation tracking, managed by `glider discover` / `glider index`
- `search.db` — FTS5 database (derived)

## CLI Interface

Each command manages one layer of the pipeline: **sources → conversations → database**

```bash
glider init           # Create data dirs, detect tools, add sources, copy skills
glider add <type> <path> # Add a source to sources.json
glider discover          # Scan sources → interactively include/exclude (--list/--include/--exclude for scripting)
glider index             # Index included conversations → update database
glider search <query>    # Query the database (JSON, ranked by bm25, default limit 20)
```

`glider init` is idempotent — overwrites template files (prompt.md, skills), seeds identity.md only if missing. Skills call `glider` directly (assumed in PATH).

## Memory System

Three layers:

1. **Identity document** (`$XDG_DATA_HOME/glider/identity.md`) — loaded in opted-in sessions, <1K tokens, manually maintained
2. **FTS5 search database** (`$XDG_DATA_HOME/glider/search.db`) — searchable archive of past conversations
3. **Search integration** — CLI-specific (e.g. `/search-chats` skill for Claude Code, calls `glider search`)

Conversations are opt-in via `conversations.json`. Nothing is indexed unless explicitly included via `glider discover`.

Projects opt in individually by referencing `$XDG_DATA_HOME/glider/prompt.md` — global AI config is never modified.

## Design Decisions

See [docs/decisions/](docs/decisions/) for ADRs on architecture, indexing strategy, data separation, and search behavior.

## ideas

 - maybe publishing and sharing sessions can be done from here as well

## todos

 - fix `cargo install --path .` — it resolves fresh deps and picks `time@0.3.47` which requires rustc 1.88.0, but local build uses pinned `time@0.3.36` from Cargo.lock. Either pin time in Cargo.toml directly or document that installation requires `cargo build --release` + manual copy until rustc is upgraded.

## coding notes

### UTF-8 string truncation

Never use raw byte slices (`&s[..n]`) on content that may contain non-ASCII characters (user messages, Claude Web exports, Cyrillic, CJK, emoji, non-breaking spaces, etc.). This panics at runtime if `n` falls inside a multi-byte character.

Safe patterns:
- For byte-length truncation: use `truncate_to_bytes(s, n)` from `database.rs` — walks char boundaries.
- For character-count truncation: use `.chars().take(n).collect::<String>()`.
- Raw byte slices are only safe for strings guaranteed to be ASCII: UUIDs, ISO timestamps, hex IDs.
