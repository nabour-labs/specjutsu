## ADDED Requirements

### Requirement: A scenario run that ran none of its tests is not a pass
When `sj test <ID>` runs a suite for the scenario and that suite reports none of the
scenario's mapped tests there as passed or failed, the run SHALL NOT pass. It SHALL exit 1 and
print `no test of <ID> ran in <package>:<runner>`, and `sj test --json` SHALL list each such
suite under `not_run`. A suite that failed to build, had a hook failure or lost a test to a
crash is reported as that instead: it gets no `no test of` line and isn't in `not_run`. A mapped test the runner reports as skipped SHALL still be recorded as
`ignored`; a test it doesn't report SHALL get no ledger record.

#### Scenario: RUN-067 A skipped test is not a pass
- **WHEN** `sj test AUTH-001` runs a vitest suite in package `app` whose report has the only mapped test, `AUTH-001 adds`, as skipped, and the runner exits 0
- **THEN** it prints `test: fail — 0 passed, 1 ignored` and `no test of AUTH-001 ran in app:vitest`, exits 1, and the ledger's only record for the test is `ignored`

#### Scenario: RUN-068 A Cargo test left out of the build is not a pass
- **WHEN** the only test mapped to AUTH-001, `auth_001_adds`, has `#[cfg(any())]` and `sj test AUTH-001` runs
- **THEN** it prints `test: fail — 0 passed` and `no test of AUTH-001 ran in .:cargo`, exits 1, and writes no ledger record

#### Scenario: RUN-069 A passing suite doesn't cover one that ran nothing
- **WHEN** AUTH-001 has a test in package `app` that passes and one in package `web` whose vitest runner writes a report with no test cases and exits 0, and `sj test AUTH-001 --json` runs
- **THEN** it exits 1, `pass` is false and `not_run` is `["web:vitest"]`

### Requirement: A runner that fails before any test is red
When a scenario run's JUnit runner exits non-zero and writes a report with no test case,
`sj test` SHALL treat the suite as failed to build
(RUN-013): it SHALL record `build-failed` for the mapped tests and show the runner's last
output lines. A runner that only says it found no test records nothing, and the run fails as one
that ran none of its tests: pytest exiting 4 or 5, or Playwright printing `Error: No tests found`
with no other line starting with an error's name (`Error:`, `SyntaxError:` and the like).

#### Scenario: RUN-070 A global setup that throws is red
- **WHEN** `sj test AUTH-001` runs a vitest suite whose runner prints `Error: setup boom`, writes a report with no test cases and exits 1
- **THEN** it prints `test: fail — build failed` with the line `Error: setup boom`, exits 1, and records `build-failed` with ID AUTH-001, printing no `no test of` line

#### Scenario: RUN-071 A runner that found no test records nothing
- **WHEN** `sj test AUTH-001` runs a playwright suite in package `app` whose runner prints `Error: No tests found.`, writes a report with no test cases and exits 1
- **THEN** it prints `no test of AUTH-001 ran in app:playwright`, exits 1 and writes no ledger record, and so does a pytest suite whose runner writes such a report and exits 4 or 5

#### Scenario: RUN-076 A Playwright file that fails to load is red
- **WHEN** `sj test AUTH-001` runs a playwright suite whose runner prints `Error: Cannot find module './nope'`, then `Error: No tests found.`, writes a report with no test cases and exits 1
- **THEN** it prints `test: fail — build failed` with the line naming `Cannot find module`, exits 1, and records `build-failed` with ID AUTH-001

### Requirement: A Cargo test that crashes its binary is red
When a test binary of a scenario run ends abnormally (Cargo reports `process didn't exit
successfully`), `sj test` SHALL record each mapped test the run didn't report as `build-failed`,
show the runner's last output lines and fail, whether or not other mapped tests passed.

#### Scenario: RUN-072 A Cargo test that aborts is red beside a passing one
- **WHEN** AUTH-001 maps to passing `auth_001_adds` in `tests/a.rs` and to `auth_001_aborts` in `tests/b.rs`, which calls `std::process::abort()`, and `sj test AUTH-001` runs
- **THEN** it exits 1, prints `build failed (.:cargo)` with the line saying the process didn't exit successfully, and records `auth_001_adds` as `passed` and `auth_001_aborts` as `build-failed`

### Requirement: A JS hook that throws is red in any run
A hook failure is a failed case that is no traced test's and either, from Vitest, is named after
a test file or after a `describe` block at any depth, or, from Jest, has a name starting
`Test execution failure:`. Every run SHALL record each traced test it selected in that file or
block once, as `build-failed`. A test that also failed keeps its `fail` line. A scenario run
that holds such a test SHALL fail and print the failure's first line; for jest-junit's JSON text
(`{"message":…,"stack":…}`) that is the first line of `message`, or of `stack` when `message` is
empty. `sj gate` reads these reports as before.

#### Scenario: RUN-073 A beforeAll that throws is red
- **WHEN** a vitest report has `AUTH-001 adds` of `app/src/a.test.ts` as skipped and a case named `app/src/a.test.ts` with the failure `hook boom`, the runner exits 1, and `sj test AUTH-001` runs
- **THEN** it exits 1, prints `app/src/a.test.ts: hook boom`, and the test's only ledger record of the run is `build-failed`, as it is after an unscoped `sj test`

#### Scenario: RUN-074 An afterAll of a nested block that throws after a passing test is red
- **WHEN** a vitest report has `g > h > AUTH-001 adds` as passed and a case named `h` with the failure `after boom`, the runner exits 1, and `sj test AUTH-001` runs
- **THEN** it exits 1, prints `app/src/a.test.ts: after boom`, and the test's only ledger record of the run is `build-failed`

#### Scenario: RUN-075 A Jest afterAll that throws is red
- **WHEN** a jest-junit report of `app/src/a.test.ts` has `AUTH-001 adds` as passed and a case with an empty classname named `Test execution failure: could be caused by test hooks like 'afterAll'.` with the failure text `{"message":"","stack":"Error: after boom\n    at Object.<anonymous>"}`, the runner exits 1, and `sj test AUTH-001` runs
- **THEN** it exits 1, prints `app/src/a.test.ts: Error: after boom`, and the test's only ledger record of the run is `build-failed`

## MODIFIED Requirements

### Requirement: Exit codes are stable
`sj test` SHALL exit 0 when every test that ran passed, 1 when any test failed, the build failed
or a scenario run ran none of a suite's mapped tests, and 2 when sj itself could not run (bad
arguments, no Cargo project, unknown scenario).

#### Scenario: RUN-009 Exit codes distinguish pass, fail and error
- **WHEN** `sj test` is run against a passing suite, a suite with one failing test, and a directory that is not a Cargo project
- **THEN** it exits 0, 1 and 2 respectively
