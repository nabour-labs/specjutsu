## Context

`gate::run` queues every Cargo target test in `cargo_jobs` without reading its suite's
`red_on_base`. Only the non-Cargo path checks for `Skip`.

## Goals / Non-Goals

Goal: `skip` means the same for a `cargo` suite as for any other.

Non-goals: `allow_unverifiable` on `cargo` suites; which suite's `red_on_base` applies when a
package has several of one runner (issue #324); `green:keep` reporting (issue #321).

## Decisions

- **Honour `skip`** where the Cargo tests are queued: a skipped test is recorded `unverifiable`
  with the suite's reason and left out of the base run, the same result as a non-Cargo test. An inline test in a skipped suite
  reports the suite's reason too, not the advice to move it to `tests/`, which wouldn't run it on
  base either.
  Rejected: refusing `skip` on `cargo` suites at config load. It stops configs that load today
  and narrows the gate spec, which promises `skip` for any suite.
- **Keep refusing `allow_unverifiable` on `cargo`**, with the message
  `` `allow_unverifiable` is not supported on cargo suites ``. Rejected: accepting it. It widens
  what a gate lets through and nobody has asked for it.

## Risks / Trade-offs

A `cargo` suite with `skip` set today passes on a base run it shouldn't have had; after this it
fails as `unverifiable`. The CHANGELOG says so.
