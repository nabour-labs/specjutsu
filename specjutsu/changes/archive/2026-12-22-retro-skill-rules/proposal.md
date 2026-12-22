## Why

Three lessons from the retros of recent changes aren't in the shipped skills yet:

- **The approved commit wasn't the PR's head.** The final review runs before `sj spec archive`, so
  the archive commit goes out unreviewed. A merge rule that needs the exact head approved then
  blocks the PR. On PR 243 a second look at that commit took 46 seconds.
- **A finding was fixed only where it was named.** Task 1.1 of `adopt-doctor-hints` needed a third
  round because each fix covered one case of the same mistake (a8228fc8, 61510236, 341d2e69).
- **A SHALL clause had no scenario.** `gate-batch-reads` promised more than its scenarios proved, and
  a `(no-scenario: …)` task built part of a requirement. GATE-204 and the clause fix came late
  (3e443d3f).

## What Changes

- `sj-finish`: a fresh reviewer checks what came after the final review's approval, the archive or a
  merge before the push and a CI fix before the merge, so the approved commit is the PR's head.
- `sj-apply`: a fix covers every case of a finding's class, and the re-review checks the class.
- `sj-propose`: check each SHALL clause against a named scenario, and each `(no-scenario: …)` task
  against the requirement it touches.
- To make room, `sj-propose`'s details on `sj spec infer` move word for word to `existing-tests.md`,
  and `sj-finish`'s on a refused cleanup to `refused-cleanup.md`.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `skills`: the three rules and the two reference files.
- `adapters`: the description of the `sj-review` agent names `sj-finish` as a caller.

## Impact

`skills/sj-finish/`, `skills/sj-apply/`, `skills/sj-propose/`, `skills/sj-review/`, the agent files `sj-finish.md`,
`sj-implement.md` and `sj-tests.md`, and their copies; the reference list and the
`sj-review` description in `crates/sj-adapters/src/claude.rs`; README, manual and changelog. No command changes.

A fourth idea, a failing test before fixing a `DONE_WITH_CONCERNS`, is left out: it rests on one weak
case.
