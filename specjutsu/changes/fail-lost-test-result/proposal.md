## Why

`sj test <ID>` on a Cargo project says pass when a selected test's binary stops before the test
reports, for example on `std::process::abort`, `std::process::exit(0)` or a segfault. A filtered
run ignores cargo's exit status, so the missing result goes unnoticed, and `sj verify` calls the
scenario passing too.

Size: small

## What Changes

- A scenario run fails when a selected test reported no result and a test binary stopped early. It
  prints a `lost` line for that test, and `--json` lists it under `lost`.
- `sj verify` reports each lost test as a problem instead of counting the scenario as passing.
- `sj verify` reuses an earlier run only when it holds a passed record for each linked test, also
  when two linked tests have the same name.

## Capabilities

### New Capabilities

### Modified Capabilities

- `run`: a lost result fails a Cargo scenario run.
- `loop`: `sj verify` reports lost results and doesn't reuse a run that has one.

## Impact

`crates/sj-runners/src/cargo.rs`, `crates/sj-core/src/run/mod.rs`,
`crates/sj-core/src/agent_loop/verify.rs` and `crates/sj-cli/src/main.rs`. Cargo suites only. The
ledger format doesn't change. PR 288 touches the same function and needs to be merged in.
