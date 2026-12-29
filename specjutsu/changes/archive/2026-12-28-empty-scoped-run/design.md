## Context

A scenario run post-filters results to the mapped tests and ignores the runner's exit code
(`run/mod.rs`, `sr.pass`), so unrelated failures don't fail it (RUN-019). `run/suite.rs` drops
report entries that match no mapped test, including Vitest's suite-level failures.

## Goals / Non-Goals

**Goals:** a scenario run passes only when its tests ran; setup and hook failures show red.

**Non-Goals:** unscoped and package runs keep their pass rules. `sj gate` is unchanged: hook
failures are returned beside the joined results, which only `sj test` and `sj verify` read.
`sj task done` still judges from the ledger, so a test that stopped being built, which leaves
no record, can close a task on older records; `sj verify` catches it. A scenario run whose tests
passed still ignores the exit code otherwise, so Vitest's "unhandled error" outside any test
or hook still passes it. A single mapped test missing from a suite that ran other mapped tests
is not reported.

## Decisions

- **Judge per suite, not per test.** A suite that ran none of its mapped tests fails the run.
  Rejected: requiring every mapped test to run, which would fail scenarios with one test per
  platform (`cfg(unix)` and `cfg(windows)`). Also rejected: judging the whole run, which lets
  one passing suite hide an excluded file in another.
- **Setup and hook failures are `build-failed`** (the user's choice), as for a file that fails
  to load. Rejected: no record, which leaves the scenario green on old records.
- **A skipped-only scenario fails** (the user's choice). The gate already refuses a skipped
  test as proof.
- **"Found no test" is read from the runner:** pytest exits 4 or 5; Playwright prints
  `No tests found` as its only error. A spec file that fails to load prints the import error
  before that line, so it stays red. Rejected: counting every empty report with a non-zero exit as red, which would record
  red for an excluded file.
- **Crashed Cargo tests belong to `fail-lost-test-result`** (the user's choice), which records
  a lost result as `failed`. Rejected: a second rule here recording `build-failed`.
- **Hook cases are read for Vitest and Jest.** Vitest names a case after the file or the
  block's own name; jest-junit adds a `Test execution failure:` case for a throwing `afterAll`.
  Two blocks with the same name in a file can't be told apart, so both go red. A failing test
  that matches a traced test stays a test failure. Playwright and pytest report a failed hook
  on the test itself.
- **A hook-failed test gets one `build-failed` record**, not its reported result too, keeping
  one record per test per run.
- **The `build-failed <ID>` fix text stays** (`run sj test <ID> to see the compile error`): that
  run shows the real cause, and rewording it changes LOOP requirements for one word.
- The requirement listing verify's fix lines for the common kinds stays as is: `not-run`, its
  fix text included, is specified in its own requirement, and `--json` carries that fix as `hint`
  like any other.

Report shapes were checked against Vitest 3.2 and 4.0, Jest 30 with jest-junit, Playwright
1.63 and 1.66 and pytest 9.

## Risks / Trade-offs

- A scenario whose only tests are `#[cfg(unix)]` (or another platform) now fails `sj test` on
  the other platforms, and `sj verify` prints `not-run` there. Accepted: nothing was proven
  there, and the fix text says to run it where it builds.
- A `build-failed` record from a broken setup counts as red, so it unblocks source edits
  although no test body ran. A test file that fails to load already does.
- A future runner version may word "no tests" differently; the run still fails, but records red.
- A report's file is joined to a test by the end of its path, so same-named files can be
  confused. A hook or case in `app/a.test.ts` that no traced test there claims can be recorded
  against `app/src/sub/a.test.ts`. Accepted: matching by the file on disk kept breaking
  reports that name files from the runner's own root, so it is left for a separate change.
- A throwing hook is not tied to a test whose `describe.each` or `it.each` value contains
  ` > `. When no other row of that test is in the report, the run says no test ran and records
  nothing. When other `describe.each` rows passed, the scenario passes although that block's
  hook threw.
