# ADR 0004: Search Behavior — Ask Before Searching

## Status

Accepted

## Context

When an AI CLI tool encounters a topic that might have relevant history in the chat archive, should it search automatically (spending tokens) or ask first? This applies to any integration, not just Claude Code.

## Decision

**The AI asks permission before searching.** Implemented per-integration:

- Claude Code: a `/search-chats` skill + a rule in `prompt.md`: "When a topic comes up that might have history in the chat archive, ask before searching."
- Other CLIs: equivalent mechanism per their configuration format

The AI may suggest searching when it recognizes a relevant topic, but waits for confirmation.

## Alternatives considered

- **Proactive search**: AI searches automatically when topics seem relevant. More seamless but spends tokens without consent and may surface unexpected personal content.
- **Manual only**: User must explicitly invoke the search command. No surprise tokens but requires user to remember the tool exists.
- **Per-session toggle**: User declares search policy at session start. Flexible but adds overhead to every session.

## Consequences

- Zero surprise token spend — user controls when search happens
- AI's suggestion to search serves as a reminder that the archive exists
- Slight friction vs fully automatic RAG, but matches the preference for control
- Behavior rule is part of the integration template, so each CLI gets appropriate instructions
