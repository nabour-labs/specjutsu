## Why

A trial of `sj` 0.8.0 on a large monorepo left three rough edges, each reproduced here:

- `sj adopt` gave a vitest package the default test globs although its `vitest.config.ts` sets
  `include: ["src/**/*.test.ts"]`. The suite then claimed tests under `test/` that only run
  against a deployed API, through a second config that adopt didn't mention.
- `sj doctor` in a fresh clone printed one `missing runner` line per package and never said that the
  only cause was that dependencies weren't installed.
- `sj doctor | head -1` ended with a panic, `failed printing to stdout: Broken pipe`, and exit code
  101. Every command that prints more than its reader takes can do the same.

## What Changes

- `sj adopt` uses the literal `include` of a package's vitest config as the suite's `tests`. When it
  can't use the `include`, it keeps the default globs and prints a note.
- `sj adopt` names every other vitest config in the package folder in a note, and adds no suite for it.
- `sj doctor` prints one `hint` line per setup command that would install the missing runners. The
  `missing runner` lines and the exit code don't change.
- `sj doctor` looks for pytest's executable instead of calling `uv`, which could create an empty `.venv`.
- When the reader of its standard output closes early, `sj` stops with no message and exit code 141,
  the code a shell reports for `git` or `cat` in the same place. It was a panic and 101.

Out of scope: `include` in a `vite.config.*`, vitest's `exclude`, Jest's `testMatch`, a suite for a
second vitest config, and showing the new notes or the hint in `sj migrate`, which picks up the globs
but already drops adopt's notes.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `config`

## Impact

`crates/sj-core/src/adopt.rs`, `crates/sj-core/src/doctor.rs`, `crates/sj-cli/src/main.rs`, their
tests, `README.md`, `site/manual.html` and `CHANGELOG.md`. No new flag, config key or dependency. An
existing `specjutsu.toml` doesn't change unless `sj adopt --force` replaces it.
