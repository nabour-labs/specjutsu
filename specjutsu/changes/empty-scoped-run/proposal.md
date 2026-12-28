## Why

`sj test <ID>` can print `test: pass — 0 passed` and exit 0 when none of the scenario's tests
ran. Reproduced with Vitest when `globalSetup` throws, when a `beforeAll` throws and when the
config excludes the test file, and with Cargo when the test is left out of the build, ignored
or aborts the process. An agent reads that as green. A throwing `afterAll` also prints `pass`
for a scenario run, although the same file fails an unscoped run.

The cause: a scenario run ignores the runner's exit code, so that unrelated failures can't fail
it, and it drops suite-level failures that match no mapped test.

## What Changes

- **BREAKING**: `sj test <ID>` exits 1 when a suite it ran for the scenario reported none of
  the mapped tests as passed or failed, including a scenario whose test is skipped. It prints
  `no test of <ID> ran in <package>:<runner>`; `--json` lists the suites under `not_run`.
- A runner that exits non-zero without reporting any test records `build-failed` for the
  mapped tests, unless it says it found no test.
- A hook that throws (Vitest `beforeAll`/`afterAll`, Jest `afterAll`) records `build-failed`
  for the tests in its file or block, and fails the scenario run.
- A Cargo test that crashes its binary records `build-failed`.
- `sj verify` prints `not-run <ID>` for a scenario whose run ran none of its tests, instead of
  relying on older ledger records.

## Capabilities

### New Capabilities

### Modified Capabilities

- `run`: what counts as a pass for a scenario run, and which failures record red.
- `loop`: `sj verify` reports a scenario whose tests didn't run.

## Impact

`crates/sj-core/src/run/mod.rs` and `run/suite.rs`, `crates/sj-runners/src/cargo.rs`,
`crates/sj-core/src/agent_loop/verify.rs`, `crates/sj-cli/src/main.rs`, CHANGELOG and docs.
A script that runs `sj test <ID>` on a skipped scenario starts failing.
