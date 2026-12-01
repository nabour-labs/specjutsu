## Context

`hook::decide` lists the active task's IDs without a red record and blocks on them, minus `[keep]` IDs. `sj task done` handles the same question with `why_unproven_against_base`, classifying scenarios against the merge-base with `gate::prepare` only when the ledger leaves an ID unproven.

## Goals / Non-Goals

**Goals:** the hook needs no red run for an ID the gate classifies as `unchanged` or `implemented`.

**Non-Goals:** requiring a green run before edits; the hook still only asks about red runs.

## Decisions

- Reuse the classification `sj task done` uses (merge-base with the default branch, `None` when the merge-base is HEAD), moved to a shared `agent_loop::base_changes`. Rejected: a hook-only text diff of the spec files, which would drift from the gate's rules (GATE-045 ordering, GATE-036 IDs).
- Classify lazily: only when some ID has no red record and is not `[keep]`, so most hook calls stay cheap.
- When classification fails, fall back to requiring red runs (fail closed), as `sj task done` does.

## Risks / Trade-offs

- [The classification reads git objects on a hook call] -> it runs only when the hook would otherwise block.
