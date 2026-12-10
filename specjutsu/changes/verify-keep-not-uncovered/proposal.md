## Why

A delta that modifies one number in an existing requirement has to copy the whole requirement and every scenario under `## MODIFIED Requirements`. The scenarios whose behaviour does not change are marked `[keep]`. `sj spec check` and `sj verify` still report each of them as `uncovered` until a task names it, although a `[keep]` scenario needs no new work: its existing tests must pass on base and head, and the gate and the pre-edit hook already treat it that way (GATE-039, ADAPT-043). Authors end up padding tasks.md with IDs only to silence the report.

## What Changes

- `sj spec check` (and so `sj verify`) no longer reports a `[keep]` scenario as `uncovered`.
- A `[keep]` scenario that is named by a task is unaffected, and a `[keep]` scenario with no linked test is still reported by the existing untested rule.

## Capabilities

### New Capabilities

### Modified Capabilities

- `authoring`: `sj spec check finds gaps between spec and tasks`

## Impact

- `crates/sj-core/src/authoring/check.rs` (the `uncovered` list) and its caller in `agent_loop/verify.rs`.
- The sj-propose skill text may drop the advice to name kept scenarios in a task.
- Docs for `sj spec check` and `sj verify`.
