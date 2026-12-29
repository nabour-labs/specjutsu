## ADDED Requirements

### Requirement: A report's file name stands for one test file of its suite
The system SHALL read each file a JUnit report names (for pytest, the module its classname
starts with) against all the suite's test files, with or without a traced test, and give that
name's cases, hooks and load errors only to the traced tests of the file it stands for:
- a name stands for the suite files whose path ends with it, as a runner may be rooted below
  the package;
- a file that a longer name of the same report stands for is not meant by a shorter name that
  ends that longer one;
- of several files, the one under the root that explains the most of the report's names is
  meant; on a tie, one the run picked; then the one nearest the package folder; and when that
  still ties, each of them;
- a name that no suite file ends with stands for the longest suite file it ends with, unless it
  is another file: the name itself when absolute, else a file of that name under the repository
  root or the package folder.

A case that names no file still joins by its titles. `sj gate` SHALL resolve a report's file
names the same way; it still doesn't act on hook failures.

#### Scenario: RUN-080 A failing test of another file is not a traced test's result
- **WHEN** `app/src/sub/a.test.ts` holds `AUTH-001 adds`, `app/a.test.ts`, also in the suite, holds only dynamic tests, a vitest or jest report has `AUTH-001 adds` passed in `src/sub/a.test.ts` and failed in `a.test.ts`, and `sj test` runs
- **THEN** it exits 1 for the failing case, and the only ledger record of `app/src/sub/a.test.ts::AUTH-001 adds` is `passed`

#### Scenario: RUN-081 A hook of another file is not recorded
- **WHEN** with `app/a.test.ts` in the suite, a report has `AUTH-001 adds` passed in `src/sub/a.test.ts` and, in `a.test.ts`, either a case `other` and a failed file hook (vitest) or `afterAll` (jest), or, for a vitest `describe` hook, `g > AUTH-001 adds` passed (as in `src/sub/a.test.ts`) and a failed case `g`, and `sj test` runs
- **THEN** it exits 1, and AUTH-001's only ledger record is `passed`

#### Scenario: RUN-082 A hook of a file outside the suite is not recorded
- **WHEN** the suite's globs are `app/src/**/*.test.ts`, a vitest report has `AUTH-001 adds` passed in `src/sub/a.test.ts` and a failed file hook of `a.test.ts` (`app/a.test.ts`), and `sj test` runs
- **THEN** it exits 1, and AUTH-001's only ledger record is `passed`

#### Scenario: RUN-083 A load error of another file is not recorded
- **WHEN** a vitest report has only the failed case `a.test.ts` named `a.test.ts`, `app/a.test.ts` is in the suite, and `sj test` runs
- **THEN** it exits 1 naming `a.test.ts`, and writes no ledger record of `app/src/sub/a.test.ts::AUTH-001 adds`

#### Scenario: RUN-084 A pytest module of another file is not a traced test's
- **WHEN** `app/tests/test_a.py` holds `test_auth_001_adds`, `app/test_a.py` is also in the suite, and a report has that name passed in classname `tests.test_a` and failed in classname `test_a`, and `sj test` runs; or a report has only the collection error of the module `test_a`
- **THEN** the only ledger record of `app/tests/test_a.py` in the first run is `passed`, and the second run writes none for it

#### Scenario: RUN-085 [keep] A runner rooted below the package still joins
- **WHEN** the suite's globs are `app/src/**/*.test.ts`, `app/a.test.ts` and `a.test.ts` also exist, a vitest report has `AUTH-001 adds` failed and a failed file hook in `a.test.ts`, and `sj test AUTH-001` runs
- **THEN** it exits 1, prints the hook's failure, and records `build-failed` for `app/src/a.test.ts::AUTH-001 adds`

#### Scenario: RUN-086 [keep] The report's other names show the runner's root
- **WHEN** `app/a.test.ts`, `app/src/a.test.ts`, holding `AUTH-001 adds`, and `app/src/b.test.ts` are in the suite, a vitest report has `AUTH-001 adds` passed in `a.test.ts` and a case in `b.test.ts`, and `sj test` runs
- **THEN** `app/src/a.test.ts::AUTH-001 adds` is recorded `passed`

#### Scenario: RUN-087 A longer name of another file doesn't join a suite file
- **WHEN** the package is `.`, its suite takes `a.test.ts` but not `sub/a.test.ts`, which is on disk, a vitest report has `AUTH-001 adds` of `a.test.ts` passed and a failed file hook of `sub/a.test.ts`, and `sj test` runs
- **THEN** it exits 1, and AUTH-001's only ledger record is `passed`

#### Scenario: RUN-088 sj gate reads a report's files the same way
- **WHEN** a new scenario's test is in `app/src/sub/a.test.ts`, and the report at base has it passed in `src/sub/a.test.ts` and a same-titled failed case in `a.test.ts` (`app/a.test.ts`, in the suite), and `sj gate` runs
- **THEN** the gate reports that the test passes on the base code

#### Scenario: RUN-089 A longer name stands for the longest suite file it ends with
- **WHEN** the package is `.`, `a.test.ts` holds `AUTH-001 adds`, `sub/a.test.ts` holds `AUTH-002 subtracts`, a vitest report names both by absolute path, has both tests passed and a failed file hook of `sub/a.test.ts`, and `sj test` runs
- **THEN** it exits 1, records `passed` for AUTH-001 and `build-failed` for AUTH-002

#### Scenario: RUN-090 [keep] A scoped run's file is preferred on a tie
- **WHEN** `app/a.test.ts` and `app/src/a.test.ts`, holding `AUTH-001 adds`, are in the suite, a vitest report has only `AUTH-001 adds` passed in `a.test.ts`, and `sj test AUTH-001` runs
- **THEN** it exits 0 and records `passed` for `app/src/a.test.ts::AUTH-001 adds`

#### Scenario: RUN-091 A tie goes to the file nearest the package folder
- **WHEN** `app/src/a.test.ts`, holding only dynamic tests, and `app/src/sub/a.test.ts`, holding `AUTH-001 adds`, are in the suite with no `app/a.test.ts`, a vitest report has only `AUTH-001 adds` failed in `a.test.ts`, and `sj test` runs
- **THEN** it exits 1 and writes no ledger record of `app/src/sub/a.test.ts::AUTH-001 adds`

#### Scenario: RUN-092 [keep] Files equally near both take the name
- **WHEN** `app/x/a.test.ts`, holding `AUTH-001 adds`, and `app/y/a.test.ts` are in the suite, a vitest report has only `AUTH-001 adds` passed in `a.test.ts`, and `sj test` runs
- **THEN** it exits 0 and records `passed` for `app/x/a.test.ts::AUTH-001 adds`
