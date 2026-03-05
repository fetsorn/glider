# ADR 0005: Integration Model — Single Install Command

## Status

Accepted (revised — merged init and install into one command)

## Context

Glider needs to set up data directories, detect installed AI CLIs, install tool-level integrations, and add source paths. Originally this was split between `glider init` (dirs, detection) and `glider init <cli>` (per-CLI setup). The boundary was blurry and added unnecessary complexity.

## Decision

**Single command: `glider init`.** It does everything:

1. Creates XDG data directories and seeds files (identity.md, prompt.md, sources.json, conversations.json)
2. Detects installed AI CLIs
3. For each detected CLI: copies skills, adds known source paths to sources.json
4. Overwrites template-derived files (prompt.md, skills) to update to latest version. Only seeds identity.md if it doesn't exist — never overwrites the user's writing.
5. Idempotent — safe to run again after installing new CLIs or updating glider

For Claude Code specifically, `glider init`:
- Copies `/search-chats` and `/glider` skills to `~/.claude/skills/`
- Adds `~/.claude/projects` as a `claude-code` source in sources.json
- Does **not** modify `~/.claude/CLAUDE.md` (see ADR 0008)

Skills assume `glider` is in PATH (same pattern as rtk). `glider init` warns if the binary is not found in PATH.

prompt.md is copied from `integrations/prompt.md` template. Re-running `glider init` after a glider update overwrites prompt.md and skills to the latest version. identity.md is only seeded on first run.

Inspired by [rtk](https://github.com/rtk-ai/rtk) which uses the same pattern for Claude Code hooks.

## Alternatives considered

- **Separate init and install**: `init` creates dirs, `install <cli>` installs per-CLI. Rejected — boundary was unclear, user had to run two commands.
- **`glider chat` (wrapper)**: Glider launches the AI CLI. Rejected — scope creep.

## Consequences

- One command to go from zero to ready
- Adding a new CLI integration means adding detection logic and templates
- User can install multiple CLI integrations simultaneously
- Re-running after glider update refreshes skills to latest version
