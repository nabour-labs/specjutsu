## Why

With two `[[package.suite]]` entries of one runner in a package, the test scan gives each file to the suite whose globs match it, but everything after the scan picks the package's first suite of that runner. A `red_on_base = "skip"` or `"assert"` on the second suite is silently ignored, a `skip` on the first also covers the second's tests, and the second suite's `command`, `env`, `setup` and `coverage` are never used for its tests (issue #324).

## What Changes

- **BREAKING:** each test follows the suite whose globs matched its file, in `sj gate` (head run, red-on-base and test-drift replay), `sj test` and `sj coverage map`: its `command`, `env` and `coverage`, and in `sj gate` its `red_on_base`, `reason` and `setup`. Cargo suites differ only in `red_on_base` and `reason`. A project with two suites of one runner can see different results.
- **BREAKING:** where a suite's command reports the whole package (`sj test` of a package, suite or everything, and the gate's full-suite run), a sibling suite's tests in that report no longer carry their scenario IDs. Their result from their own suite still does.
- `sj verify` reuses a recorded result for a scenario only when the record carries its ID, so a sibling suite's pass isn't taken as the test's own.
- `sj test <package>:<runner>` runs every suite of that runner in the package, not only the first.
- `allow_unverifiable` is accepted on any skipped suite, not only a package's first suite of a runner, and covers that suite's tests only.
- A change that turns `allow_unverifiable` on for another suite, or moves a test glob or file from a suite without it into one with it, fails with `allow-unverifiable-added <package>:<runner>`.

## Capabilities

### New Capabilities

### Modified Capabilities

- gate: the suite a test follows, and the `allow_unverifiable` rules.
- run: which suite `sj test` runs a test with.
- config: where `allow_unverifiable` is accepted.
- drift: which suite's `coverage` command maps a test.
- loop: which recorded results `sj verify` reuses.

## Impact

`crates/sj-core`: the test scan, `gate.rs`, `gate/test_drift.rs`, `run/mod.rs`, `drift.rs`, `config.rs`. `README.md`, `site/manual.html` and `CHANGELOG.md`. No new flag or config key.
