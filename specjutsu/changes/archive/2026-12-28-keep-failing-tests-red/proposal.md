## Why

A scenario with several linked tests takes its latest result from whichever record was written
last. When the first of three tests fails and the other two pass, `sj status` counts the
scenario as proven, `sj ledger` reports `latest passed`, and strict `sj task done` checks the
box. The ledger is the evidence the loop rests on, so it must not report a pass while a linked
test fails.

## What Changes

- A scenario's latest result is the worst of its tests' current results: failed, build-failed,
  passed, ignored.
- Red-before-green is judged per run, so a run with a failing test is never the green.
- A test's result stays until that test runs again, or a run that ran the whole scenario
  (a passing `sj test`, `sj test <ID>` or `sj verify`, or `sj gate`) replaces it. A package, a
  suite or `--affected` run, and a run that failed or lost a test's result, can't hide a
  failing test.
- Ledger records gain an optional `whole` list. The format version is unchanged.
- `sj verify` doesn't reuse a run while the ledger holds the scenario red.

## Capabilities

### Modified Capabilities

- `ledger`: how a scenario's latest result and proof are worked out, and what a record holds.
- `loop`: `sj status` and `sj task done` follow; `sj verify` reuses fewer runs.

## Impact

`crates/sj-core/src/ledger.rs`, `gate.rs`, `run/mod.rs`, `agent_loop/mod.rs`, `agent_loop/verify.rs`;
README, site manual and CHANGELOG. `sj status`, `ledger`, `spec show`, `view`, `task done` and
`verify` can now report red where they reported passed.
