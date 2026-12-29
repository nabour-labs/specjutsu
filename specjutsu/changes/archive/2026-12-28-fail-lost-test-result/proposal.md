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
- The ledger records a lost test as `failed`, so the scenario stays red, `sj task done` refuses and
  `sj verify` doesn't reuse the run.

Known limits:

- Only `sj test <ID>` and `sj verify` detect lost tests. A package, `--affected` or unscoped run
  still fails on a crash through cargo's exit status, but not on `std::process::exit(0)`.
- A selected test compiled out on this platform counts as lost when some other test binary of the
  run stops early.
- In a whole-workspace run, a same-named test in a file the scenario doesn't use can supply a
  missing result.
- A source file built into two targets, such as a module of both `lib.rs` and `main.rs`, gives two
  results, so one can stand in for a same-named lost test elsewhere.
- A same-named test in a shared module, such as `tests/common/mod.rs` or a `#[path]` module, isn't
  counted, so it can stand in for a lost one.
- A lost test is recorded under its function name, but a later pass under its libtest path, such as
  `a::foo_001_adds` for a test in a module. A package, `--affected` or unscoped run that passes it
  without running its scenario whole leaves the scenario `latest failed`; a whole run, such as
  `sj test <ID>` or `sj verify`, clears it.

The new `run` requirement extends three existing ones, which stay as written: the output also has
`lost` lines, `--json` also has `lost`, and the ledger also records a test that reported nothing
when it is lost.

## Capabilities

### New Capabilities

### Modified Capabilities

- `run`: a lost result fails a Cargo scenario run.
- `loop`: `sj verify` reports lost results and says how to fix them.

## Impact

`crates/sj-runners/src/cargo.rs`, `crates/sj-core/src/run/mod.rs`,
`crates/sj-core/src/agent_loop/verify.rs` and `crates/sj-cli/src/main.rs`. Cargo suites only. The
ledger format doesn't change. PR 288 touches the same function and adds a by-name
check of its own for lost results; when merged in, this check replaces it.
