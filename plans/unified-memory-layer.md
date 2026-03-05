# Plan: Unified Memory Layer — Glider

## Context

AI CLI tools start each session from zero. Hosted AI (Claude Web, ChatGPT) maintains context through memories and chat history search. Glider replicates this locally with: an identity document + sqlite FTS5 search + CLI-specific integrations.

The tool is general-purpose and publishable. Personal data stays in XDG directories.

## Architecture

### This repo — the public tool

```
src/                  # Rust CLI (single binary)
Cargo.toml
integrations/
  prompt.md           # System prompt template
  claude-code/        # Skill templates
docs/decisions/       # Architecture Decision Records
plans/
CLAUDE.md
README.md
```

### XDG data (`~/.local/share/glider/`) — all glider-managed files

```
~/.local/share/glider/
  identity.md           # Who the user is, <1K tokens, manually maintained
  prompt.md             # System prompt (copied from template, user-editable)
  sources.json          # Source paths (managed by glider add/init)
  conversations.json    # Conversation tracking (managed by glider discover/index)
  search.db             # FTS5 database (derived)
```

### XDG config (`~/.config/glider/config.json`) — user preferences (optional)

User-set preferences such as search result limit, snippet length, default status for new conversations. Absent by default; glider uses hardcoded defaults if missing.

### Wiring into Claude Code

Per-project opt-in. Add to any project's `CLAUDE.md`:
```
@~/.local/share/glider/prompt.md
```

`prompt.md` (copied from `integrations/prompt.md` template):
```
@identity.md

## Memory
A searchable archive of past conversations is available via /search-chats or `glider search`.
When a topic comes up that might have relevant history, ask before searching.
```

Global AI config is never modified.

---

## Component details

### 1. Identity document (`identity.md`)

- Lives at `~/.local/share/glider/identity.md`
- Maintained by the user — not auto-generated
- Under 1K tokens, evolves over time
- Seeded as an empty file by `glider init`

### 2. Registry (`conversations.json`)

Tracks all known conversations across all sources with abstract short IDs. Source-specific refs (UUIDs, session IDs, filenames) are hidden behind `cw-01`, `cc-01`, `md-01` etc.

```json
[
  {
    "id": "cw-01",
    "source": "claude-web",
    "ref": "d4fb0667-4d5b-...",
    "name": "Example conversation title",
    "message_count": 432,
    "indexed_count": 432,
    "date_range": "2026-02-06 — 2026-03-02",
    "status": "included"
  }
]
```

**Statuses:**
- `new` — just discovered. Not indexed. Awaiting decision.
- `included` — gets indexed and kept up to date.
- `excluded` — never indexed, never re-discovered.

**Update detection:** `message_count` (from source) vs `indexed_count` (in DB). When source grows, new messages are appended via `INSERT OR IGNORE`.

**Message IDs:** Content-addressed per source type:
- Claude Web: message UUID from the export
- Claude Code: `hash(session_id + line_number)` — stable because JSONL is append-only
- Markdown: `hash(file_path)`

### 3. FTS5 builder (`src/`)

Rust binary. Crates: `clap`, `serde`/`serde_json`, `rusqlite` (with FTS5 feature), `zip`.

Integration templates (`integrations/prompt.md`, skill files) are kept in version control for editing but embedded in the binary at compile time via `include_str!`. This way `glider init` works without the source repo being present.

#### Parsers

| Source | Parser | What it indexes |
|---|---|---|
| Claude Web | `parse_claude_web()` | `conversations.json` → human + assistant messages |
| Claude Code | `parse_claude_code()` | `*.jsonl` → type "user" + "assistant", text blocks only (concatenate `type=="text"` blocks, skip tool_use/tool_result entirely). Conversation name: `"{project} — {first_message[:50]}"` where project = basename of `cwd` field. |
| Markdown | `parse_markdown()` | Whole file as one message, sender `"human"` |

When multiple Claude Web exports contain the same conversation UUID, the source listed later in config takes precedence.

#### Database schema

```sql
CREATE TABLE messages (
  id TEXT PRIMARY KEY,
  conversation_id TEXT,
  conversation_name TEXT,
  source TEXT,
  sender TEXT,
  timestamp TEXT,
  content TEXT
);

CREATE VIRTUAL TABLE messages_fts USING fts5(
  content, conversation_name,
  content='messages', content_rowid='rowid'
);
```

#### CLI commands

**`glider init`** — setup:
1. Create XDG data directories and seed empty files
2. Copy prompt.md template from repo
3. Detect installed AI CLIs and install integrations (skills)
4. Add known source paths to config (e.g. `~/.claude/projects`)
5. Idempotent — safe to re-run. Overwrites template-derived files (prompt.md, skills) to update to latest version. Only seeds identity.md if it doesn't exist — never overwrites the user's writing.

**`glider add <type> <path>`** — add source:
1. Append `{"type": "<type>", "path": "<path>"}` to sources.json (skip if exact type+path already exists)
2. Files stay where they are — glider reads in place
3. Both zip and folder supported for formats that come as zip exports

**`glider discover`** — registry management:
1. Scan all sources (warn on stderr if a source path is missing, continue)
2. Diff against conversations.json by `ref`, add new conversations as `"new"`
3. Interactive by default: prompt user to include or exclude each new conversation
4. Flags: `--list` (JSON, no prompts), `--include <id>`, `--exclude <id>`
5. `--refresh`: re-scan all sources and update `name`, `message_count`, `date_range` for existing entries matched by `ref`. Never touches `status` or `indexed_count`. Adds genuinely new conversations as `"new"` as usual. Use after a naming format change or to detect message count growth before indexing.
6. Save updated conversations.json

**`glider index`** — sync:
1. Load conversations.json (warn on stderr if a source path is missing, continue)
2. For `"included"`: if `message_count > indexed_count` → index new messages via `INSERT OR IGNORE`
3. For entries in DB but no longer `"included"` → delete from DB
4. Save registry, print summary

Re-indexing is append-only: new messages are inserted, existing messages (matched by ID) are skipped. If a source vanishes, previously indexed messages remain in the DB.

**`glider search <query>`** — query:
1. Run FTS5 MATCH against search.db, ranked by `bm25()`
2. Return JSON output: matching messages with conversation name, timestamp, sender, snippet
3. Default limit: 20 results. `--limit <n>` and `--offset <n>` for paging.
4. JSON-first — primary consumer is AI via skills. Human-readable format can be added later.

### 4. Search skill (`integrations/claude-code/search-chats/SKILL.md`)

- Invoked as `/search-chats <query>`
- Calls `glider search` (assumes glider is in PATH)
- Returns matching messages with conversation name, timestamp, sender, snippet
- The prompt instructs the AI to ask permission before searching — not proactive

---

## Files to create/modify

| File | Action |
|---|---|
| `Cargo.toml` | Create — Rust project with dependencies |
| `src/main.rs` | Create — CLI entry point with clap subcommands |
| `src/config.rs` | Create — XDG paths, config loading/saving |
| `src/registry.rs` | Create — registry operations |
| `src/database.rs` | Create — FTS5 database operations |
| `src/parsers/` | Create — claude_web, claude_code, markdown parsers |
| `src/commands/` | Create — init, add, discover, index, search implementations |
| `integrations/prompt.md` | Create — system prompt template |
| `integrations/claude-code/search-chats/SKILL.md` | Create — search skill |
| `integrations/claude-code/glider/SKILL.md` | Create — glider management skill |
| `.gitignore` | Create — ignore build artifacts |

## Verification

1. `glider init` — creates XDG dirs, seeds files, detects CLIs
2. `glider add claude-web ~/Downloads/export.zip` — adds source to config
3. `glider discover` — lists conversations, interactively include some
4. `glider index` — builds search.db with included conversations
5. `sqlite3 ~/.local/share/glider/search.db "SELECT count(*) FROM messages"`
6. `glider search "some term"` — returns matching messages
7. `/search-chats some term` — skill works in Claude Code
8. Re-run `glider index` — fast, skips already-indexed
9. Exclude a conversation via `glider discover`, re-run `glider index` — messages removed
10. Add newer export with more messages — `glider index` detects growth, re-indexes
