## Why

A `cargo` suite can set `env` in `specjutsu.toml`, and the gate's `setup` and the drift coverage
command get it. The Cargo runs that test the code don't: `sj test`, the gate's head, base and
replayed runs, and `sj verify`'s build check all ignore it, with no message. A project that sets
a variable its tests need sees them fail in `sj`, while the other runners get theirs.

## What Changes

- Every `cargo` process `sj` starts to build or run tests gets the `env` of the `cargo` suites,
  over the variables `sj` inherited.
- In the gate's base and replayed runs, the gate's own `CARGO_TARGET_DIR` still wins, so they
  stay in `target/sj-base` and the replay's folder.
- **BREAKING** `specjutsu.toml` is refused when two `cargo` suites give one variable different
  values, since one `cargo test --workspace` run can have only one.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `config`: the conflict between `cargo` suites' `env`.
- `run`: `sj test` applies it.
- `gate`: the head, base and replayed runs apply it.
- `loop`: `sj verify`'s build check applies it.

## Impact

`crates/sj-core` (config, run, gate, verify), `crates/sj-runners` (`cargo.rs` functions take the
environment), README and CHANGELOG.
