## Context

`Suite::env` is applied by `run_suite` and the gate's `setup` (both for non-Cargo suites only) and the drift coverage
command. The Cargo runs go through `sj_runners::cargo` (`cargo_test_detailed`,
`cargo_test_failures`, `cargo_test`, `cargo_build_workspace_tests`), which take no environment.

## Goals / Non-Goals

**Goals:** every Cargo build and test run `sj` starts sees the `cargo` suites' `env`.

**Non-Goals:** `cargo locate-project` and `cargo metadata` (they build nothing). No change for other runners.

## Decisions

- **Apply, don't reject** (the user's choice). Rejecting `env` on a `cargo` suite would break
  configs that use it for `coverage`.
- **One environment for all Cargo runs:** the union of the `cargo` suites' `env`. The head run
  and `sj test` run the whole workspace once, so a variable can't differ per package.
  Rejected: the last suite wins (silent), and one run per package (slower, and changes what
  `sj test` builds). Separate Cargo workspaces in one repository,
  which `sj verify` and the base runs build one by one, share the union too, so suites that differ
  only for `coverage` are refused as well. Accepted: `sj adopt` declares one `cargo`
  suite, and one rule is easier to predict than one per command.
- **Conflicting values are a config error**, checked at load like other bad config.
- **The gate sets `CARGO_TARGET_DIR` after the suite's env** in the checkout runs. Rejected: the
  suite wins, which would build base code into the head's folder. In the head run, `sj test` and
  `sj verify`, the suite's `CARGO_TARGET_DIR` applies.

## Risks / Trade-offs

- A variable such as `RUSTFLAGS` in `env` now rebuilds what a plain `cargo test` built. That is
  what the project asked for.
- A change can edit `env` in its own `specjutsu.toml` and so affect the base run, as it already
  can for non-Cargo suites.
- Names are compared as written, though Windows ignores their case.
