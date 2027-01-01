## Why

A change can move files into a suite that accepts unverifiable tests, and the gate says nothing.
A `playwright` suite without `tests` takes its glob from `testDir` in `playwright.config`, which
the gate reads from the checkout for both sides: the merge base's suites are placed by head's
`testDir`, and the two "default globs" compare as equal whatever they are. So a pull request
that only edits `testDir` can add a test that never ran on the old code and pass with a warning.

## What Changes

- The merge base's default `playwright` glob comes from the merge base's `playwright.config`,
  both when globs are compared and when test files are placed, following a symbolic link.
- A changed `testDir` on a package's `playwright` suite without `tests`, where a suite of the
  pair accepts, now fails with `allow-unverifiable-added <package>:playwright` unless the change
  has a `config` exemption. `sj verify` reports the same line.

## Capabilities

- Modified: `gate`

## Impact

`crates/sj-core/src/gate.rs`, `crates/sj-core/src/testscan/mod.rs`, their CLI tests, README,
`site/manual.html` and CHANGELOG. No new flag, config key or public API.
