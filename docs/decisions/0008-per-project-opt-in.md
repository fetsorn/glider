# ADR 0008: Per-Project Opt-In

## Status

Accepted

## Context

Should glider identity and search context be loaded in every AI CLI session, or only in sessions where the user explicitly wants it? Coding sessions in project repos (e.g. `~/projects/my-app`) may not benefit from — or may be distracted by — personal identity and conversation history. But some coding sessions do benefit from it, and dedicated conversational sessions always need it.

The user wants to choose per-session which sessions get glider context.

## Decision

**Glider never modifies global AI CLI config.** Context injection is per-project.

For Claude Code, each project opts in by adding a single line to its `CLAUDE.md`:

```
@~/.local/share/glider/prompt.md
```

Projects without this line are completely unaffected — no identity, no search instructions, no extra tokens.

`glider init claude` only installs tool-level features (skills) that are available but inactive until invoked. It does not touch `~/.claude/CLAUDE.md`.

For dedicated conversational sessions, the user creates a workspace directory with a CLAUDE.md that references glider:

```bash
mkdir ~/conversations
echo '@~/.local/share/glider/prompt.md' > ~/conversations/CLAUDE.md
```

## Alternatives considered

- **Global injection**: `glider init` adds `@glider` to `~/.claude/CLAUDE.md`. Every session loads identity. Simplest but forces context into coding sessions that don't need it. User would have to uninstall to get clean sessions.
- **`--system-prompt` flag**: Identity loads only when user passes a specific flag. Works but doesn't compose well — the flag overrides other system prompts.
- **Working directory detection**: Glider context loads only when running claude from the XDG data dir. Too restrictive — user might want glider in a project repo too.

## Consequences

- Coding sessions stay clean by default — zero overhead from glider
- User has full control over which projects get identity and search
- A dedicated conversational workspace is just a directory with a one-line CLAUDE.md
- Skills (search-chats, glider) are still available in all sessions via install — they just don't add system context unless the project opts in
- Slight additional setup per project (one line in CLAUDE.md) but this is a conscious choice, not friction
