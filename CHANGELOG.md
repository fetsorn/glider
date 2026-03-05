# Changelog

All notable changes to this project will be documented here.

Format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/).

## [0.0.1] — 2026-03-05

Initial release. Core indexing and search loop working.

### Added

- `glider discover --list` — scan sources, populate conversations.json, output JSON
- `glider discover --include <id>` / `--exclude <id>` — set conversation status
- `glider discover --refresh` — re-scan sources and update metadata for existing entries without touching status or indexed_count
- `glider index` — index included conversations into FTS5 database (append-only, INSERT OR IGNORE)
- `glider search <query>` — BM25-ranked JSON search, default limit 20, `--limit` flag
- Source types: `claude-web` (zip or folder), `claude-code` (JSONL sessions), `markdown` (single file)
- Claude Code conversation names prefixed with project basename from `cwd` field: `project — first message`
- UTF-8-safe snippet truncation (`truncate_to_bytes`) — no panics on Cyrillic, CJK, non-breaking spaces
- XDG data layout: `~/.local/share/glider/` holds `sources.json`, `conversations.json`, `identity.md`, `prompt.md`, `search.db`
