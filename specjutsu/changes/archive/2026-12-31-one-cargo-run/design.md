## Context

`run_tests_limited` plans one entry per `(package, suite)`. A Cargo entry ignores its suite: it
calls `run_cargo` at the project root with the whole scope. Only the suite scope stops after the
first Cargo suite, and the scenario scope merges the Cargo suites of one package.

## Goals / Non-Goals

**Goals:** one Cargo run (build, then test) per `sj test`, in one place.

**Non-Goals:** which Cargo packages a scope builds is unchanged: `sj test <package>` and
`<package>:cargo` on a configured path still run the whole workspace. Projects with only `cargo`
suites already run once. `sj gate` and `sj coverage map` are unchanged.

## Decisions

- Drop every Cargo plan after the first, after all scopes have planned, and remove the suite
  scope's own `break`. Rejected: a check in each scope's arm, which is how the arms came to differ.
- The one run keeps the first planned package's `<package>:cargo` name, as a project with only
  `cargo` suites does today. Rejected: one entry per package repeating the same result, which
  would name packages as failed for tests that aren't theirs.

## Risks / Trade-offs

- [A failing test of package `y` is reported under `x:cargo`] → the `fail` line still names the
  test and its IDs; projects with only `cargo` suites already report this way.
