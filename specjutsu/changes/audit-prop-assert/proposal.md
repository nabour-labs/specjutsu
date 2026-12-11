## Why

`sj audit` and `sj gate` count Rust assertions with `\b(?:debug_)?assert\w*!`. `\b` does not match between `_` and `assert`, so the proptest macros `prop_assert!`, `prop_assert_eq!` and `prop_assert_ne!` are not counted. A property test whose body uses only those is reported `assertion-free-test` and fails the gate, although it asserts. PR #116 had to rewrite `crates/sj-core/tests/hook_cap.rs` with plain `assert!` to pass.

## What Changes

- The Rust assertion count includes `prop_assert!`, `prop_assert_eq!` and `prop_assert_ne!`, alongside `assert*!` and `debug_assert*!`.
- A test with no assertion at all is still `assertion-free-test`.

## Capabilities

### New Capabilities

### Modified Capabilities

- `audit`: `Tests that lose or lack assertions are reported`

## Impact

- `crates/sj-core/src/audit.rs` (`count_assertions`), `crates/sj-cli/tests/audit_cmd.rs`.
- `CHANGELOG.md`. The gate reuses the same count, so it inherits the fix.
