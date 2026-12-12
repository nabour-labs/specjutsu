## Why

A user adopted specjutsu on a TypeScript monorepo with six vitest packages. `sj adopt` found one of them, a package without test files failed every `sj test` run, and a new test file importing code that didn't exist yet left its scenarios `untested` instead of red. They hand-edited suites and wrote throwaway stubs to get a red run.

Kind: bug

## Current Behaviour

- `sj adopt` gives a JS package a vitest or jest suite only when the package's own `dependencies`/`devDependencies` list the runner or it has a `vitest.config.*`/`jest.config.*`. A package with `"test": "vitest run"` whose vitest comes from the workspace root's `devDependencies` gets `no runner detected`.
- vitest exits 1 with `No test files found` when a package has no test files, so `sj test` fails that suite even though nothing failed.
- When a vitest test file fails to load (`Cannot find module './nope'`), a plain `sj test` or `sj test <package>` prints the load error but records nothing in the ledger, so the file's scenarios stay `untested`. Only `sj test <ID>` recorded them as red.

## Expected Behaviour

- A package's `test` script naming `vitest` or `jest` selects that runner, and so does the runner in the workspace root's dependencies when the package holds a JS test file.
- `sj test` passes `--passWithNoTests` to vitest and jest, so a suite with no test files is an empty pass.
- A traced test in a file that fails to load is recorded as a build failure (red:compile) in every run, whatever its scope.

## Unchanged Behaviour

- A workspace package with no test script, no test files and no runner of its own still gets `no runner detected`, even when the root lists vitest.

## Impact

`crates/sj-core/src/adopt.rs`, `crates/sj-core/src/run/suite.rs`, `crates/sj-core/src/run/mod.rs`; README and the manual.
