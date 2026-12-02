## Context

`cargo_test_detailed` builds with `cargo test --no-run <args>` and then runs `cargo test <args> -- <filters>`. Cargo stops at the first failing test binary unless told otherwise. `sj gate` already passes `--no-fail-fast`.

## Goals / Non-Goals

**Goals:** a Cargo run in `sj test` executes every selected test binary, whatever fails before it.

**Non-Goals:** changing how results are parsed, or how non-Cargo runners stop.

## Decisions

- Add `--no-fail-fast` to the run step in `cargo_test_detailed`, so every caller and scope gets it. Rejected: adding it to `Selection::cargo_args`, which also feeds the `--no-run` build step, where it has no meaning.
- Every scope, not only the whole workspace: a scenario or package scope can span several binaries too.

## Risks / Trade-offs

- [A failing run takes longer] -> the missing results are the point, and passing runs are unaffected.
