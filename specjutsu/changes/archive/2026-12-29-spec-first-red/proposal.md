## Why

A change's specs can reach the default branch before its code. Against the merge-base its
scenarios then read as unchanged, or implemented once a test appears, and neither needs a red run.
The pre-edit hook lets source edits through with no failing test, `sj task done` accepts a test
written after the code, and the gate records a test that passes on base as `green:linked`, which
passes unnoticed beside any other proven scenario.

## What Changes

- A scenario is **waiting for its code** when, on the merge base, an open change adds or really
  modifies it and its task is still unticked (no ticked task names it).
- The pre-edit hook and `sj task done` require a red run for a waiting scenario, as for an added
  or modified one. **BREAKING:** an edit or a task done that passed before can now be refused.
- `sj gate` and `sj verify` classify a waiting scenario as added or modified once the branch ticks
  a task naming it, or adds or edits a test for it. **BREAKING:** its tests must then fail on base;
  one that passes there is `green-on-base`, not `green:linked` (mark the scenario `[keep]` for
  behaviour that already exists). Archiving the change, even with `--force`, takes on all of them.
  Other branches are unaffected.
- **BREAKING:** code merged with its task left unticked can no longer just be ticked in a later
  pull request: ticking takes the scenario on, and its passing test is `green-on-base`. Mark the
  scenario `[keep]`.
- `sj drift` shares the classification, so a taken-on waiting modified scenario whose test didn't
  change is now reported `stale-test` (and fails under `[drift] fail = true`).
- Under an unproven waiting scenario whose test is unchanged, `sj task done` says to add or change
  a test before running the gate.

## Capabilities

### Modified Capabilities

- `gate`: waiting scenarios are classified as added or modified.
- `loop`: `sj task done` and `sj verify` require a red run for them.
- `adapters`: the pre-edit hook requires a red run for them.

## Impact

`crates/sj-core`: `gate.rs` (`prepare`), `agent_loop/mod.rs` (`classify_against_base`), `hook.rs`,
`agent_loop/task.rs`. README, manual and changelog.
