## Why

`sj watch` keeps the last record as each scenario's result. One run records several tests of one
scenario, so a failing test followed by a passing one prints `failed` and then
`passed (was failed)` within that run, and the passing record resets the red streak. A scenario
with one failing and one passing test can then never be reported stuck. `sj status`, `sj ledger`
and `sj task done` already take the worst of a scenario's tests (#288); watch should agree.

## What Changes

- **BREAKING** A test line is printed per scenario per test run, not per ledger record. It shows
  the scenario's latest result after the run, as `sj status` would (renumbers aside), and `(was …)` compares it
  with the result before the run. Scenarios named by the same records of a run share a line when
  both results match.
- **BREAKING** `stuck_after` counts test runs in a row that leave a scenario not passed, not
  records. Five failing tests in one run count once.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- loop: `sj watch`'s test lines and stuck warning.
- config: what `[watch] stuck_after` counts.

## Impact

`crates/sj-core/src/agent_loop/watch.rs`, which calls `ledger::steps`; a doc comment in
`config.rs`; `README.md`, `site/manual.html` and `CHANGELOG.md`.
