## Why

`sj test` prints the first 20 lines of a failing test's output and then `… N lines more`. When the line that says what failed (the panic or assertion message) comes after line 20, the output hides exactly what the reader needs, and the only recourse is a raw test log that the project's own instructions discourage reading. A user hit this: a real failure printed `… 2 lines more` where the useful line should have been.

## What Changes

- A failure excerpt keeps the lines that carry the failure message even when they fall past the line limit, and says how many other lines were cut.
- `sj test --verbose` prints a failing test's full output.

## Capabilities

### New Capabilities

### Modified Capabilities

- `run`: `Output shows failures only`

## Impact

- `crates/sj-core/src/run/mod.rs` (`excerpt`), the printer in `crates/sj-cli/src/main.rs`, and the `--json` shape if the excerpt changes.
- Docs for `sj test`.
