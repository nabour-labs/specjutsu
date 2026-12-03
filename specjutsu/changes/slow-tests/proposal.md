## Why

A user's AUTO-007 test needed a 30-second timeout. Every task re-runs its suites, so slow scenarios add up across a change, and nothing in specjutsu shows which tests are slow. The ledger keeps no timing, `sj test` prints none, and the advice to inject a clock instead of waiting sits at the end of `sj-debug/condition-based-waiting.md`, which an implementer writing a new test never reads.

## What Changes

- Each ledger record keeps the test's time in milliseconds, `ms`, when the runner reports one. JUnit reports (vitest, Jest, pytest, Playwright, `junit` suites) carry a per-test `time`; stable Cargo libtest output has none, so Cargo records have no `ms`. Old records stay valid.
- `sj test` prints one `slow` line per test that took at least the slow threshold, slowest first, after the summary. `sj test --json` gives each test's `ms`.
- `specjutsu.toml` takes `[test] slow_after`, whole seconds, at least 1, default 5.
- `sj verify` warns `slow <ID> <test> <secs>s (over <N>s)` for each scenario it checks whose latest recorded run of a test took at least the threshold. A warning, not a problem: `verify: ok` stays ok.
- `sj-apply`'s `writing-good-tests.md` says to keep tests fast: inject a clock or scheduler and advance it rather than wait, and never raise a timeout to make a test pass.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `ledger`: records keep a test's time.
- `run`: `sj test` reports slow tests.
- `config`: the `[test] slow_after` setting.
- `loop`: `sj verify` warns about slow scenarios.
- `skills`: `writing-good-tests.md` covers fast tests.

## Impact

`sj-runners` (JUnit `time`), `sj-core` ledger, run, config and verify, `sj-cli` output, the sj-apply reference file and its copies, README, manual and CHANGELOG. The ledger format version is unchanged: `ms` is optional.
