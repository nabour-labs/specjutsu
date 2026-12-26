## Why

The gate replays a scenario's `test(<ID>)` commit on head's code with the environment the gate
itself runs in. A test that doesn't clear a variable the code later branches on passes on a
developer's machine and fails as `test-weakened` on CI, where `GITHUB_ACTIONS` is set (issue
#262, from PR #261). Nothing in the finding says why, or how to reproduce it.

The issue also asks for a way to accept head's harness fix without a comment-only commit. That
way exists: an empty `test(<ID>)` commit becomes the last test commit, so nothing is left to
replay (GATE-162). The gate lists an edit made in or after the scenario's first `feat(<ID>)`
commit as `test-edited`. It only needs documenting.

## What Changes

- When the run has `CI` or `GITHUB_ACTIONS` set to `true`, the `test-weakened` fix line names
  them and shows how to reproduce the failure locally.
- README: the replay sees the run's environment, how to reproduce a CI-only failure, and the
  empty `test(<ID>)` commit, with what it gives up: the red commit's test is no longer run on
  head's code. `test-edited` lists only edits made in or after the first `feat(<ID>)` commit;
  an earlier edit, or any edit when there is no such commit, isn't listed. The user chose
  README only for the empty commit, so the gate's output doesn't suggest it.
- Manual: the `test-weakened` row says a CI-only failure can come from the environment.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `gate`

## Impact

`crates/sj-core/src/gate/test_drift.rs` and its tests, `README.md`, `site/manual.html`,
`CHANGELOG.md`. No new flag, setting or exit code; what passes and fails is unchanged.
