## Why

`red_on_base = "skip"` with a `reason` is accepted on a `cargo` suite, but `sj gate` runs its
tests on base anyway and records them as red. A project that skips a suite because it can't run on
old code, such as tests against a deployed service, gets a base run it asked not to have. Only the
test-drift replay honours the setting for Cargo suites, so the two disagree (issue #323).

Kind: bug

## Current Behaviour

A `cargo` suite declares `red_on_base = "skip"`, `reason = "needs staging"`, and MATH-001's only
test `math_001_adds` fails on base and passes at head. `sj gate` prints
`gate: pass — 1 scenario proven (1 red:assert)`.

## Expected Behaviour

The test is not run on base. `sj gate` fails with
`unverifiable MATH-001 math_001_adds (needs staging)`, or passes with that line as a warning under
`--allow-unverifiable`, as it already does for a skipped suite of any other runner.

## Unchanged Behaviour

- A `cargo` suite without `skip` still runs on base, also beside a skipped one.
- A skipped suite's tests still run at head.
- `allow_unverifiable` is still refused on a `cargo` suite. Only the message changes, since
  "which always run on base" is no longer true.

## Capabilities

Modified: `gate`, `config`.

## Impact

`crates/sj-core/src/gate.rs` (queuing Cargo tests for the base run), `crates/sj-core/src/config.rs`
(one error message), `README.md`, `site/manual.html`, `CHANGELOG.md`.

A project with `skip` on a `cargo` suite now fails `sj gate` on added, modified or implemented
scenarios tested there unless it passes
`--allow-unverifiable`.
