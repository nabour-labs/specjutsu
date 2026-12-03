## Why

A user reworded a scenario that several tests are tagged with. Some of those tests fail on base
and some pass, because the edit changes part of the behaviour. The gate has no honest way
through: without `[keep]` every tagged test must be red on base, with `[keep]` every one must be
green. What is left is untagging the tests that pass, which throws away coverage, or editing them
until they fail. An `implemented` scenario (GATE-023) already accepts this mix; a modified one
does not.

The same user added a scenario after its code existed. `sj verify` reported `no red run recorded`
although `sj gate` proved the scenario red on base. The ledger only knows `sj test` runs, so there
was nothing to run that would satisfy verify, and the message did not say what to do.

## What Changes

- For a **modified** scenario, the gate accepts a test that passes on base when the change left
  that test alone, provided a test the change added or edited is red on base. The pass is listed
  as an `info` line. Every test must still pass at head.
- Nothing else gets easier: a green-on-base test the change added or edited still fails the gate,
  as does a modified scenario with no red test, and any mix on an added scenario.
- `sj gate` records the scenarios it proves red on base in the ledger, so `sj verify` and
  `sj task done` accept that proof. `sj verify` still does not run base itself.
- `sj verify` and `sj task done` print a `fix:` line under each `unproven` line.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `gate`: red-on-base for modified scenarios with several tests.
- `ledger`: the gate's proof is recorded.
- `loop`: verify and task done accept it, and say how to fix an unproven scenario.

## Impact

- `crates/sj-core/src/gate.rs` (`evaluate`, `prepare`, `run`), `audit.rs` (its `body_key` is
  shared), `ledger.rs`, `agent_loop/mod.rs`, `agent_loop/verify.rs`, `agent_loop/task.rs`, and
  `crates/sj-cli/src/main.rs`.
- README.md, site/manual.html, CHANGELOG.md and the sj-propose, sj-apply and sj-verify skills.
- `sj gate` now writes to `.specjutsu/ledger/`, as `sj test` and `sj verify` already do.
- Builds on `archive-by-id`, which reworked the same `prepare` and `run` functions.
- No new dependencies.
