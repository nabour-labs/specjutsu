## Why

The pre-edit hook (`sj hook claude pre-edit`, `sj hook check-edit` and the other agents' hooks) blocks a source edit until every scenario the active task names has a red ledger record, exempting only `[keep]` scenarios. A scenario the gate classifies as `unchanged` against the merge-base, such as a `## MODIFIED Requirements` copy whose text did not change, can never get a red run, so in `guided` and `strict` mode a task naming it can never edit source. `sj verify` and `sj task done` already ask for a red run only for added and modified scenarios (LOOP-034, LOOP-035); the hook did not apply the same rule. Confirming an `[assumed]` contract by dropping the marker makes such copies more common.

Kind: bug

## Current Behaviour

- Base `main` has AUTH-002. On a branch, a change copies AUTH-002 unchanged under `## MODIFIED Requirements` and its active task names AUTH-002, with no red run. Editing `src/lib.rs` in strict mode exits 2 with `write a failing test for AUTH-002 first (sj test AUTH-002)`.

## Expected Behaviour

- The same edit exits 0: a scenario the gate classifies as unchanged or implemented against the merge-base needs no red run before source edits.

## Unchanged Behaviour

- A task that also names AUTH-003, added by the change with no red run, still blocks with `write a failing test for AUTH-003 first (sj test AUTH-003)`, and names only AUTH-003.
- Without a default branch or merge-base, or when the classification can't be read, every non-`[keep]` scenario still needs a red run.

## What Changes

- The pre-edit hook skips scenario IDs the gate classifies as `unchanged` or `implemented` against the merge-base with the default branch, the same rule `sj verify` and `sj task done` use.

## Capabilities

### Modified Capabilities

- adapters: the pre-edit hook's red-run requirement.

## Impact

`sj-core::hook::decide` and `agent_loop`'s classification helper. No CLI or file format change. The classification is worked out only when the ledger leaves an ID without a red run.
