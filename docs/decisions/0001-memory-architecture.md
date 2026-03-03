# ADR 0001: Memory Architecture for Cross-Context Awareness

## Status

Accepted

## Context

Hosted AI tools (Claude Web, ChatGPT) maintain context awareness across conversations via memories and chat references. AI CLI tools lack this — each session starts fresh. We need a way to give AI CLI tools comparable awareness of who the user is and what has been discussed in past conversations across platforms (Claude Web, Claude Code, Perplexity, ChatGPT, manual notes).

## Decision

Three-layer architecture:

1. **Identity document** — a hand-maintained file (<1K tokens) loaded into every session. Replaces auto-generated memories with something the user controls directly.
2. **FTS5 full-text search** — a sqlite database indexing past conversations from all sources. Queried on demand, not loaded into context by default.
3. **Search integration** — a CLI-specific mechanism to query the FTS5 database from within a session (e.g. a `/search-chats` skill for Claude Code).

Glider manages data and integrations only. It never wraps or launches AI tools.

## Alternatives considered

- **LLM-generated summaries/index**: Higher quality but costs tokens to build and rebuild. Rejected in favor of zero-LLM approach.
- **Extractive summaries** (first/last messages, topic segmentation): Considered for an always-loaded index, but conversations are too long and drift too much for static summaries to be useful. FTS handles retrieval better.
- **Embedding-based vector search** (FAISS, sentence-transformers): Better semantic matching but heavier install, more engineering effort. FTS5 is good enough and ships with rusqlite.
- **Always-loaded conversation index**: Would cost 4-6K tokens per session. Rejected — FTS on-demand is cheaper and the identity document covers the persistent context need.

## Consequences

- Zero ongoing token cost for indexing (no LLM calls)
- Per-session cost: ~1K tokens for identity.md (always), variable for search results (only when used)
- User maintains identity.md manually — more effort but more control
- FTS is keyword-based, not semantic — won't find conceptually related content unless words match
- Architecture is AI-tool-agnostic — any CLI that can read a file and run a shell command can use it
