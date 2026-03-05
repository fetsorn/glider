# ADR 0006: CLI-Agnostic Design

## Status

Accepted

## Context

The initial design was built around Claude Code specifically. But the core problem — AI CLI tools lack persistent memory across sessions — applies to any AI CLI (aider, continue, cursor, copilot CLI, etc.). The data layer (identity document, FTS5 database, registry) has nothing Claude-specific in it.

## Decision

**Glider is generic over AI CLI tools.** Claude Code is the first integration, not the only target.

The architecture splits into:
- **Core** (CLI-agnostic): `glider discover`, `glider index`, `glider search`, identity management, FTS5 indexing, conversations.json. Works the same regardless of which AI tool consumes the data.
- **Integrations** (CLI-specific): `glider init <cli>`. Each integration knows how to wire identity and search into a specific tool's configuration format.

Any AI CLI that can read a text file (for identity) and execute shell commands (to query sqlite) can be integrated.

## Alternatives considered

- **Claude Code only**: Simpler scope but artificially limited. The data layer is already agnostic — making the tool agnostic costs almost nothing.
- **Plugin architecture**: Each CLI integration as a separate installable plugin. Over-engineered for current scope — a directory of templates per CLI is sufficient.

## Consequences

- README and docs frame Claude Code as an example, not the only target
- Integration templates live under `integrations/<cli>/` — adding a new one is self-contained
- Core CLI commands (`discover`, `build`, `search`) never reference any specific AI tool
- The `glider` CLI name and subcommand interface may change during alpha
- Implemented in Rust — distributes as a single binary with no runtime dependencies
