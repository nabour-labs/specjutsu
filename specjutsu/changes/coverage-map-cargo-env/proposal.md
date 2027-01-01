## Why

All `cargo` suites share one `env`: `sj test`, `sj gate` and `sj verify` give every Cargo run
the variables of them all. `sj coverage map` doesn't: a `cargo` suite's `coverage` command gets
only that suite's own `env`. A variable set on one suite and needed to build the workspace makes
the map fail, or record other lines, while the tests themselves pass.

Size: small

## What Changes

- `sj coverage map` gives a `cargo` suite's `coverage` command the `env` of every `cargo` suite,
  over the variables `sj` inherited.
- Suites of other runners still get only their own `env`.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `drift`: the `env` of the coverage command.

## Impact

`crates/sj-core/src/drift.rs`, its CLI tests, README, `site/manual.html` and CHANGELOG.
