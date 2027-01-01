## MODIFIED Requirements

### Requirement: Scope selects scenarios, packages or suites across runners
`sj test SCOPE` SHALL accept a scenario ID (run only its linked tests, in every suite that has one), a package path (run every suite in it) or `<package>:<runner>` (run every suite of that runner in the package). A test of a non-Cargo suite SHALL run with the `command` and `env` of the suite whose globs matched its file. A result SHALL carry a test's scenario IDs only when it comes from that test's own suite: a command that reports the whole package may also run a sibling suite's tests, and those results carry none. One `sj test` SHALL run Cargo at most once, whatever its scope and however many `cargo` suites the project has, in one package or several. With no scope it SHALL run every suite. In a project that also has a suite of another runner, that one Cargo run SHALL be listed as one suite, named after the first package in `specjutsu.toml` order whose `cargo` suite the scope selects: a scenario run selects the packages that hold its tests, and `--affected` with any affected member selects every `cargo` suite. The summary SHALL count results across suites and name each suite that failed.

#### Scenario: RUN-016 A scenario with tests in two runners runs both
- **WHEN** CHAT-002 links to one vitest unit test in `apps/app` and one Playwright test in `apps/app/e2e`
- **THEN** `sj test CHAT-002` runs only those two tests, one per runner, and reports both

#### Scenario: RUN-017 A single suite can be selected
- **WHEN** `sj test apps/app:playwright` runs
- **THEN** only the Playwright suite of `apps/app` runs

#### Scenario: RUN-093 A scenario run uses each test's own suite
- **WHEN** two `vitest` suites of one package set different `env` values, CHAT-002's only test is in the second, and `sj test CHAT-002` runs
- **THEN** the runner gets the second suite's `env`, and the first suite doesn't run

#### Scenario: RUN-094 A suite scope runs every suite of the runner
- **WHEN** package `apps/app` has two `playwright` suites with different `command` values, and `sj test apps/app:playwright` runs
- **THEN** both commands run

#### Scenario: RUN-095 Two cargo suites of a package run Cargo once for a scenario
- **WHEN** in a project that also has a `vitest` suite, MATH-001 has one test in each of a package's two `cargo` suites, and `sj test MATH-001` runs
- **THEN** it reports 2 tests passed, not 4

#### Scenario: RUN-096 A cargo suite scope runs Cargo once
- **WHEN** in a project that also has a `vitest` suite, a package has two `cargo` suites with one passing test each, and `sj test <package>:cargo` runs
- **THEN** it reports 2 tests passed, not 4

#### Scenario: RUN-097 A sibling suite's run gives a test's result no scenario ID
- **WHEN** two `vitest` suites have commands that both report the whole package, CHAT-002's test is in the second and passes only with that suite's `env`, and `sj test` runs
- **THEN** the failure from the first suite's run has no scenario ID, and the pass from the second suite's run has CHAT-002

#### Scenario: RUN-098 Two cargo suites of a package run Cargo once with no scope or the package
- **WHEN** package `.` has two `cargo` suites with one passing test each, the project also has a `vitest` suite with no test files, and `sj test` or `sj test .` runs
- **THEN** it reports 2 tests passed, not 4

#### Scenario: RUN-099 Cargo suites of two packages run Cargo once
- **WHEN** packages `x` and `y` each have a `cargo` suite with one passing test, the project also has a `vitest` suite with no test files, and `sj test --json` runs
- **THEN** `passed` is 2, and `suites` names `x:cargo` once and no `y:cargo`

#### Scenario: RUN-100 A scenario with tests in two packages runs Cargo once
- **WHEN** in the project of RUN-099, MATH-001 has one test in `x` and one in `y`, and `sj test MATH-001 --json` runs
- **THEN** `passed` is 2, not 4, and `suites` names `x:cargo` once and no `y:cargo`

#### Scenario: RUN-101 An affected run runs Cargo once
- **WHEN** in the project of RUN-099, only `y/src/lib.rs` changed since the merge-base, neither member depends on the other, and `sj test --affected --json` runs
- **THEN** `passed` is 1, not 2, and `suites` names `x:cargo` once and no `y:cargo`
