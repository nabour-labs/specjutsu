## Why

`sj test` runs `cargo test` without `--no-fail-fast`, so Cargo stops at the first failing test binary. The tests in later binaries never run, and their failures are neither printed nor recorded. On a machine without `pwsh`, DIST-006 and DIST-007 always fail in `crates/sj-cli/tests/install_scripts.rs`, so a plain `sj test` reports those two and hides a failure in `loop_cmd`.

Kind: bug

## Current Behaviour

- A crate has `tests/a.rs` with failing test `a_fails` and `tests/z.rs` with failing test `z_fails`. `sj test` reports `1 failed` and lists only `a_fails`.

## Expected Behaviour

- `sj test` reports `2 failed` and lists both `a_fails` and `z_fails`.

## Unchanged Behaviour

- `sj test FOO-001` runs a test the name filter also matches, which fails; it belongs to no FOO-001 mapping, so the run still passes and reports only the mapped test.

## Impact

`sj-runners::cargo::cargo_test_detailed`. The gate already passes `--no-fail-fast`. No CLI or file format change. A run with a failing binary takes longer because the remaining binaries run too.
