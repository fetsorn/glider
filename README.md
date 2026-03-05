# Glider

> **Alpha** — CLI interface and data formats may change.

A memory layer for AI CLI tools, giving them persistent identity and searchable conversation history. The same context awareness that hosted AI gets from memories and chat references, but running locally and under your control.

## What it does

AI CLI tools start each session from zero. If you use them for ongoing conversations (not just one-off tasks), you lose continuity between sessions. Glider fixes this with three things:

1. **Identity document** — a short file you maintain describing who you are, what you're working on, what matters. Loaded into sessions that opt in.
2. **Full-text search** — a sqlite FTS5 database indexing your past conversations from multiple sources (AI chat exports, CLI sessions, manual notes). Searched on demand, not loaded by default.
3. **Search integration** — a way to query the archive from within your AI CLI session.

Glider manages data and integrations. It never wraps or launches your AI tool — you run that however you like. Projects opt in individually — coding sessions stay clean unless you want glider there.

## Quick start

```bash
# Build and install
cargo install --path .

# Install — creates data dirs, detects tools, adds known sources, copies skills
glider init

# Add a chat export (zip or unzipped folder — both work)
glider add claude-web ~/Downloads/export.zip

# Discover conversations and interactively choose which to include
glider discover

# Build the search index
glider index

# Enable glider in a project
echo '@~/.local/share/glider/prompt.md' >> ~/my-project/CLAUDE.md

# Start a conversation
cd ~/my-project
claude --system-prompt 'behave like claude web' --model claude-opus-4-6
```

Everything is optional and extensible. No exports? The index is empty — no errors. No identity yet? Sessions work fine without it. Add things when you need them.

## CLI

Each command manages one layer of the pipeline:

```
sources → conversations → database
```

```bash
glider init           # Create data dirs, detect tools, add sources, copy skills
glider add <type> <path> # Add a source to sources.json
glider discover          # Scan sources → show conversations → interactively include/exclude
glider index             # Index included conversations from registry → update database
glider search <query>    # Query the database (JSON output, ranked, default limit 20)
```

`glider init` is idempotent — safe to run again. It detects newly installed CLIs and overwrites template-derived files (prompt.md, skills) to update to the latest version. identity.md is only seeded on first run — never overwritten.

## Sources

### `glider add`

Register exports by type and path. Files stay where they are — glider reads them in place.

```bash
glider add claude-web ~/Downloads/export.zip
glider add claude-web ~/archives/claude/2026-03-03/
glider add markdown ~/notes/reflections.md
```

Sources are stored in `$XDG_DATA_HOME/glider/sources.json`:

```json
{
  "sources": [
    {"type": "claude-code", "path": "~/.claude/projects"},
    {"type": "claude-web", "path": "~/Downloads/export.zip"}
  ]
}
```

`glider init` also adds sources to this list (e.g. Claude Code sessions at `~/.claude/projects`). All sources are treated identically regardless of how they were added.

When the same conversation appears in multiple sources, the source listed later in sources.json takes precedence.

### `glider discover`

Scans all sources, updates conversations.json with new entries, and interactively prompts you to include or exclude them. Warns on stderr if a source path is missing (does not error out).

Flags for scripting and AI skills:

```bash
glider discover --list            # JSON output, no prompts
glider discover --include cw-03   # Set a conversation to included
glider discover --exclude cc-07   # Set a conversation to excluded
```

### Supported types

| Type | Format | Reads from |
|---|---|---|
| `claude-web` | `conversations.json` | zip or folder |
| `claude-code` | Session JSONL | `~/.claude/projects/` |
| `markdown` | Plain `.md` files | single file |

Claude Code parsing extracts text content only — `tool_use` and `tool_result` blocks are skipped. Conversation names are derived from the first human message (like Claude Code's resume view). Markdown files are indexed as a single message with sender `"human"`.

Adding new source types (ChatGPT, Perplexity, etc.) means adding a type keyword and parser — the rest of the pipeline is source-agnostic.

### Artifacts and generated files

Claude Web exports (`conversations.json`) contain only conversation text — not artifacts (documents, code files, HTML, etc.) generated during the session. Those exist only in the browser UI. To include them in glider's search index, download them manually and register each file as a `markdown` source:

```bash
glider add markdown ~/notes/my-artifact.md
glider add markdown ~/downloads/report.html
```

Any plain-text file works — glider treats the whole file as a single searchable entry.

### Growing conversations

When a newer export contains more messages for the same conversation, new messages are appended on `glider index` (`INSERT OR IGNORE`). If a source vanishes, previously indexed messages remain in the database.

## Opting in per project

Glider does not modify global AI config. Each project chooses whether to load glider by referencing it in its own configuration.

### Claude Code

Add to any project's `CLAUDE.md`:

```
@~/.local/share/glider/prompt.md
```

That project now has your identity and search available. Projects without this line are unaffected.

For a dedicated conversational workspace, create a directory with just a `CLAUDE.md` that references glider:

```bash
mkdir ~/conversations
echo '@~/.local/share/glider/prompt.md' > ~/conversations/CLAUDE.md
cd ~/conversations
claude --system-prompt 'behave like claude web' --model claude-opus-4-6
```

## Conversational workspace

A natural place for glider-enabled conversation is a single high-level directory — not a coding project, but a place to discuss projects, directions, and ideas across all of your work. The conversation sessions from this directory get indexed by glider and become searchable context for future sessions.

Over time the directory accumulates markdown notes: overviews, decisions, reflections on different areas of work. These are written by you or collaboratively during conversation. If a note is good enough to inform future sessions directly, add it as a `markdown` source and it too becomes searchable.

The AI in these sessions can reference past conversations (`glider search`), read code in nearby directories if you point it there, and help you think at a level above any single project.

### Other CLIs

The architecture supports any AI CLI that can read a text file for system context and execute shell commands. Each CLI has its own opt-in mechanism. Adapters live in `integrations/<cli>/`.

## Tool-level integrations

`glider init` detects installed CLIs and sets up tool-level integrations that don't inject context into every session.

### Claude Code

Installs skills (available everywhere but only active when invoked):
- `/search-chats <query>` — search the conversation archive (calls `glider search`)
- `/glider discover` — scan for new conversations (calls `glider discover`)
- `/glider index` — rebuild the search index (calls `glider index`)

Skills assume `glider` is in PATH (same as how rtk works).

Does **not** modify `~/.claude/CLAUDE.md`. Context injection is per-project.

## Identity

Edit `~/.local/share/glider/identity.md` whenever you want. Keep it under 1K tokens — this is loaded into every opted-in session. Write it in your own words: who you are, what you're working on, what matters to you right now.

The identity document is not auto-generated. It's yours to maintain.

## Architecture

```
This repo (public, publishable)
├── src/                  # Rust CLI (single binary)
├── Cargo.toml
├── integrations/
│   ├── prompt.md         # System prompt template (embedded in binary at compile time)
│   └── claude-code/      # Skill templates (embedded in binary at compile time)
├── docs/decisions/       # Architecture Decision Records
└── plans/

$XDG_DATA_HOME/glider/ (personal, private)
├── identity.md           # Who you are
├── prompt.md             # System prompt (copied from template, user-editable)
├── sources.json          # Source paths (managed by glider add/init)
├── conversations.json    # Conversation tracking (managed by glider discover/index)
└── search.db             # FTS5 database (derived)

$XDG_CONFIG_HOME/glider/config.json (optional)
└── user preferences (search limit, snippet length, etc.)
```

## Design decisions

See [docs/decisions/](docs/decisions/) for Architecture Decision Records.

## Building

```bash
cargo build --release
# Binary at target/release/glider
```

Or install directly:

```bash
cargo install --path .
```

### Dependencies

Rust crates (managed by Cargo):
- `clap` — CLI argument parsing
- `serde` / `serde_json` — JSON serialization
- `rusqlite` — SQLite with FTS5 support
- `zip` — reading zip archives
