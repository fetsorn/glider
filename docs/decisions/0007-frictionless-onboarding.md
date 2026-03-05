# ADR 0007: Frictionless Onboarding

## Status

Accepted (revised — init merged into install, discover is interactive with scripting flags)

## Context

The initial design required the user to manually create directories, write an identity document, add exports, discover conversations, hand-edit conversations.json, and build the index — all before starting their first conversation. This front-loads too much work and creates failure points for users who don't have exports yet or aren't ready to write an identity document.

## Decision

**`glider init` does everything automatically. All features are optional and additive.**

`glider init`:
1. Creates XDG data directories and seeds empty files
2. Copies prompt.md template from repo
3. Detects installed AI CLIs and installs integrations for each
4. Adds known source paths to config (e.g. `~/.claude/projects`)

After install, the user can immediately start a conversation. Nothing is required before first use:
- No exports? Index is empty, no errors.
- No identity document content? Sessions work without it.
- No conversations.json decisions? Nothing is indexed until the user runs discover.

`glider discover` is interactive by default — it shows new conversations and prompts the user to include or exclude them inline. For scripting and AI skills, flags provide non-interactive access: `--list` (machine-readable output), `--include <id>`, `--exclude <id>`, `--refresh` (re-scan and update metadata for existing entries). No hand-editing of JSON required for the common case.

Features are added incrementally:
- User writes identity when they want to
- User adds exports when they have them
- User curates conversations.json through interactive discover

**In-session management via skills.** For Claude Code, `/glider discover` and `/glider index` skills allow managing the memory layer from within a session.

## Alternatives considered

- **Step-by-step manual setup**: README walks user through each step. Thorough but high friction.
- **Non-interactive-only discover + manual JSON editing**: Simpler implementation but poor UX for the most common operation. Flags are provided alongside interactive mode, not instead of it.

## Consequences

- First conversation happens within seconds of `glider init`
- Users who just want identity (no search) get value immediately
- Users who just want search (no identity) also get value immediately
- Interactive discover eliminates the main friction point (hand-editing JSON)
- install is idempotent — running it again detects new CLIs without breaking existing setup
