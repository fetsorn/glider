# ADR 0002: Opt-in Indexing with conversations.json

## Status

Accepted

## Context

The FTS5 database indexes conversations from multiple sources (Claude Web, Claude Code, ChatGPT, Perplexity, markdown notes). We need to decide whether conversations are indexed by default (opt-out) or only when explicitly chosen (opt-in). Users have conversations that are personal, some meaningful for cross-context recall and some not.

## Decision

**Opt-in with a registry.** Nothing is indexed unless the user explicitly sets its status to `"included"` in `conversations.json`.

The registry (`$XDG_DATA_HOME/glider/conversations.json`) tracks all known conversations with:
- **Abstract short IDs** (`cw-01`, `cc-01`, `md-01`) — the user never needs to think about UUIDs, session IDs, or filenames
- **Status**: `new` (just discovered), `included` (indexed), `excluded` (ignored permanently)
- **Update detection**: `message_count` vs `indexed_count` — when a conversation grows, new messages are appended via `INSERT OR IGNORE`
- **Message IDs**: content-addressed per source (Claude Web: export UUID, Claude Code: hash of session + line number, markdown: hash of file path)

`glider discover` manages conversations.json. Interactive by default; flags (`--list`, `--include <id>`, `--exclude <id>`) for scripting and AI skills. `--refresh` re-scans all sources and updates `name`, `message_count`, `date_range` for existing entries without touching `status` or `indexed_count`.

Indexing is append-only: new messages are inserted, existing messages are skipped by ID. If a source vanishes, previously indexed messages remain in the DB.

## Alternatives considered

- **Opt-out (exclude list)**: Index everything, maintain a list of exclusions. Rejected — too much noise from coding sessions and throwaway conversations.
- **Flat include.txt with raw IDs**: Simpler but leaks implementation details. User would need to know whether something is a UUID or session ID. Rejected in favor of abstract conversations.json.

## Consequences

- User must explicitly include each conversation — slight friction but full control
- `glider discover` reduces friction by showing what's available
- conversations.json is the single source of truth; DB is derived and can be rebuilt
- Adding a new source type only requires a new parser — conversations.json format is source-agnostic
