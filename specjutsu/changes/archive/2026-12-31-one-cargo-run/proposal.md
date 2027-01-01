## Why

A Cargo run builds and tests the whole workspace, but an unscoped `sj test` plans one run for
every `cargo` suite in `specjutsu.toml` once the project also has a suite of another runner. Two
`cargo` suites, in one package or in two, run every Rust test twice and double the counts.
`sj test <package>`, `sj test --affected` and a scenario with tests in two packages do the same.
A `<package>:cargo` run, a scenario run within one package and `sj test <member>` for a Cargo
member that isn't a configured package already run Cargo once.

## What Changes

- One `sj test` runs Cargo at most once, whatever its scope and however many `cargo` suites the
  project has.
- A second package's `<package>:cargo` entry is no longer listed: not in `--json` `suites` or
  `not_run`, the summary's suite names or a `no test of <ID> ran in` line. The one entry is
  named after the first package whose `cargo` suite the scope selects. An `--affected` run
  selects them all, so it names the first package even when only another one changed.

## Capabilities

### Modified Capabilities

- `run`: Cargo runs once per `sj test`.

## Impact

- `crates/sj-core/src/run/mod.rs` (scope planning), tests in `crates/sj-cli/tests/`.
- `README.md`, `site/manual.html`, `CHANGELOG.md`.
