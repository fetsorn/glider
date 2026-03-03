# ADR 0010: Duplicate Conversation Resolution — Last Added Wins

## Status

Accepted (provisional — documented for future refactor)

## Context

The same conversation UUID can appear in multiple sources — for example, two Claude Web exports from different dates. We need a rule for which source to use when indexing.

## Decision

**Last added wins.** The config sources list is ordered. When the same conversation UUID appears in multiple sources, the source listed later in config takes precedence. This is natural — users typically `add` newer exports after older ones.

The user can reorder config entries manually to change precedence (rare edge case).

## Alternatives considered

- **Most messages wins**: Use whichever source has more messages. Rejected — a newer export doesn't always have more messages (conversations can be deleted or trimmed). The heuristic is unreliable.
- **Merge all sources**: Combine messages from all sources for the same UUID. Most complete but complex to implement and hard to reason about.
- **Timestamp comparison**: Compare export dates. Requires reliable timestamps which not all formats provide.

## Consequences

- Simple, predictable rule
- User has full control via config order
- May need revisiting if more sophisticated merge logic is needed later
- The ordered config list is an implementation detail that could change — the important invariant is that duplicate resolution is deterministic
