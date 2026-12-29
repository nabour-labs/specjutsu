## Why

A JUnit report's file is joined to a traced test by the end of its path, so a case, hook or
load error of `app/a.test.ts`, which the runner names `a.test.ts`, can be recorded against
`app/src/sub/a.test.ts`. That marks a scenario red for another file's failure, or green or red
on base for the wrong test in `sj gate`. empty-scoped-run accepted this as a known limit.

Kind: bug

## Current Behaviour

- A failing case of `a.test.ts` that no traced test there claims joins the same-titled test of
  `app/src/sub/a.test.ts`, although the report also names `src/sub/a.test.ts`.
- A file hook or load error of `a.test.ts` is recorded against `app/src/sub/a.test.ts`, and so
  is a `describe` hook when `a.test.ts` has a same-titled test in that block.
- A pytest case or collection error of the module `test_a` (`app/test_a.py`) joins
  `app/tests/test_a.py`.
- With a root package, a hook of `sub/a.test.ts`, outside the suite's globs, is recorded
  against `a.test.ts`.

## Expected Behaviour

A name in a report stands for one test file of its suite, and only the traced tests of that file
take its cases, hooks and load errors. `sj gate` reads reports the same way.

## Unchanged Behaviour

- A runner rooted below the package (Vitest `root`, Playwright `testDir`, Jest `rootDir`,
  pytest `rootdir`) still joins: `a.test.ts` is `app/src/a.test.ts`, whatever same-named files
  outside the suite's globs exist.
- The other names in a report, and the files a scoped run picked, still tell which same-named
  suite file is meant.
- A case that names no file still joins by its titles.

## Impact

`crates/sj-core/src/run/suite.rs` (`match_cases`, `hook_failures`, `run_suite`) and
`crates/sj-core/src/testscan/mod.rs` (listing a suite's test files). `sj test`, `sj verify`
and `sj gate`.
