# run Specification

## Purpose
Run a project's tests through `sj` with output small enough for an agent to read: only what failed, tied to the scenario IDs those tests prove.

## Requirements

### Requirement: sj test runs the project's tests
`sj test` SHALL run the project's Cargo tests from the project root, defaulting to the current directory or the directory given by `--root`. With no scope, it SHALL run every test in the workspace.

#### Scenario: RUN-001 Run the whole workspace with no scope
- **WHEN** `sj test` is run in a Cargo workspace with no scope argument
- **THEN** every test in the workspace runs
- **AND** the summary counts every test that ran

### Requirement: A scope narrows the run
`sj test SCOPE` SHALL treat a scope shaped like a scenario ID (`PREFIX-NNN`) as a scenario and run only the tests mapped to it, using the same mapping rules as `sj trace`. A scope that is a configured package path, or `<package>:<runner>`, SHALL select that package's suites. Any other scope SHALL be treated as a Cargo package name.

#### Scenario: RUN-002 A scenario ID runs only its mapped tests
- **WHEN** `sj test GATE-004` is run and two tests map to GATE-004
- **THEN** only those two tests run
- **AND** tests mapped to other scenarios do not run

#### Scenario: RUN-003 A scenario ID with no mapped test is an error
- **WHEN** `sj test` is given a well-formed scenario ID that no test maps to
- **THEN** no tests run
- **AND** sj reports that the scenario has no mapped test and exits 2

#### Scenario: RUN-004 Any other scope selects a package
- **WHEN** `sj test sj-core` is run in a workspace containing package `sj-core`
- **THEN** only the tests of package `sj-core` run

### Requirement: Output shows failures only
By default `sj test` SHALL print one summary line, then for each failing test only: its name, the scenario IDs it maps to, and a short excerpt of its failure output. The excerpt SHALL always include the lines that state the failure (panic, assertion or error message with its expected and actual values), even when they fall after the excerpt limit. `sj test --verbose` SHALL print the whole failure output of each failing test instead of an excerpt. Passing and ignored tests SHALL be counted in the summary but not listed, except for the `slow` lines of RUN-020.

#### Scenario: RUN-005 All passing prints a single line
- **WHEN** every test that ran passes and none is slow
- **THEN** the output is one summary line with the passed and ignored counts and no per-test lines

#### Scenario: RUN-006 A failing test is listed with its IDs and an excerpt
- **WHEN** test `gate_004_untested` (mapped to GATE-004) fails with a panic message
- **THEN** the output lists `gate_004_untested` with `GATE-004`
- **AND** shows an excerpt of its failure output that includes the panic message
- **AND** does not list any passing test

#### Scenario: RUN-007 Long failure output is truncated
- **WHEN** a failing test produces more failure output than the excerpt limit
- **THEN** the excerpt is cut at the limit and marked as truncated

#### Scenario: RUN-022 A failure message past the limit is still shown
- **WHEN** a failing test prints 25 lines of output and its panic message `assertion failed: left == right` is line 24
- **THEN** the excerpt includes that panic message line, and the truncation marker counts only the lines left out

#### Scenario: RUN-023 Verbose prints the whole failure output
- **WHEN** `sj test --verbose` runs a failing test that prints 25 lines of output
- **THEN** all 25 lines are printed and no truncation marker appears

### Requirement: Build failures are reported as build failures
When the tests fail to compile, `sj test` SHALL report a build failure, show the compiler's error lines rather than an empty test summary, and SHALL NOT report the run as zero tests passing.

#### Scenario: RUN-008 A compile error is shown, not hidden
- **WHEN** a test file in scope does not compile
- **THEN** the summary says the build failed
- **AND** the output includes the compiler's `error` lines
- **AND** sj exits 1

### Requirement: Exit codes are stable
`sj test` SHALL exit 0 when every test that ran passed, 1 when any test failed, a selected test was
lost, the build failed or a scenario run ran none of a suite's mapped tests, and 2 when sj itself could not run (bad
arguments, no Cargo project, unknown scenario).

#### Scenario: RUN-009 Exit codes distinguish pass, fail and error
- **WHEN** `sj test` is run against a passing suite, a suite with one failing test, and a directory that is not a Cargo project
- **THEN** it exits 0, 1 and 2 respectively

### Requirement: JSON output for tools
`sj test --json` SHALL print one JSON object holding the run's outcome, the counts, the build-failure flag, and for each test that ran: its path, result and mapped scenario IDs.

#### Scenario: RUN-010 --json lists every test with its IDs and result
- **WHEN** `sj test --json` runs a suite with one passing and one failing mapped test
- **THEN** stdout is a single JSON object
- **AND** it contains both tests with their results and scenario IDs
- **AND** the exit code is the same as without `--json`

### Requirement: Runners report results through JUnit XML
For the `vitest`, `jest`, `pytest`, `playwright` and `junit` runners, the system SHALL run the suite with a JUnit XML reporter writing to a temporary file. It SHALL read each test's result (`passed`, `failed`, `skipped`), its failure message and its location from that report. A traced test SHALL match a report entry by file and test name.

#### Scenario: RUN-011 A vitest failure is reported with its scenario and message
- **WHEN** `sj test` runs a vitest suite where `it("AUTH-003 rejects expired token")` fails with `expected 401, got 200`
- **THEN** the output lists `rejects expired token` with AUTH-003 and an excerpt containing `expected 401, got 200`, and exits 1

#### Scenario: RUN-012 A pytest pass prints one line
- **WHEN** `sj test python/worker` runs a pytest suite where all 12 tests pass
- **THEN** the output is one summary line counting 12 passed, and the exit code is 0

#### Scenario: RUN-013 No report means a build failure
- **WHEN** a vitest suite fails before writing its report (e.g. a TypeScript syntax error in a test file)
- **THEN** the run is reported as a build failure with the runner's error lines, not as zero tests, and exits 1

#### Scenario: RUN-014 The generic junit runner runs any command
- **WHEN** a suite declares `runner = "junit"`, `command = "make test"` and `report = "build/junit.xml"`
- **THEN** `sj test` runs `make test` in the package directory and reads results from `build/junit.xml`

### Requirement: Suites run with their package's tools
Each suite SHALL run in its package directory with a default command derived from the runner and the detected package manager or environment: `pnpm exec`, `npx` or `yarn` for Node runners, and `uv run` when the package has `uv.lock`, otherwise `python -m`, for pytest. A suite MAY override the command and add environment variables.

#### Scenario: RUN-015 pytest in a uv project runs through uv
- **WHEN** package `backend` has `uv.lock` and a pytest suite with no command override
- **THEN** the suite runs `uv run pytest` with the JUnit reporter in `backend/`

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

### Requirement: A Cargo run continues past a failing test binary
`sj test` SHALL run every selected Cargo test binary even when an earlier one fails, and SHALL report the failures of all of them. A failing test that the scope's name filter matches but the scenario does not map to SHALL NOT fail the run.

#### Scenario: RUN-018 Failures in two test binaries are both reported
- **WHEN** a crate has `tests/a.rs` with failing test `a_fails` and `tests/z.rs` with failing test `z_fails`, and `sj test` is run
- **THEN** the run fails with `a_fails` and `z_fails` both listed as failed
- **AND** the failed count is 2

#### Scenario: RUN-019 [keep] An unmapped failure the filter also matches doesn't fail a scenario run
- **WHEN** `sj test FOO-001` is run, `foo_001_adds` passes, and `xfoo_001_adds`, which maps to no scenario, fails
- **THEN** the run passes and reports only `foo_001_adds`

### Requirement: sj test reports slow tests
After its summary line, `sj test` SHALL print one line `slow    <test> (<IDs>) <secs>s` for
each test that ran and took at least the slow threshold, slowest first, naming the test as
its `fail` line does, with the time in seconds to one decimal place. The ` (<IDs>)` part
SHALL be left out for a test with no IDs. A test with no reported time SHALL never be
listed. `sj test --json` SHALL give each test's time as `ms`, and leave it out when the
runner reports none.

#### Scenario: RUN-020 A test over the threshold is listed as slow
- **WHEN** the slow threshold is 5 seconds and a vitest run of `app/src/window.test.ts` reports `auto_007 holds the window` (AUTO-007) at 31.2 s, `auto_008 opens the window` (AUTO-008) at 6.0 s and `auto_009 closes it` at 0.4 s, all passing
- **THEN** after the summary `sj test` prints `slow    app/src/window.test.ts::auto_007 holds the window (AUTO-007) 31.2s`, then `slow    app/src/window.test.ts::auto_008 opens the window (AUTO-008) 6.0s`, and no line for `auto_009 closes it`

#### Scenario: RUN-021 JSON output carries each test's time
- **WHEN** `sj test --json` runs a vitest test reported at 0.250 s and a Cargo test
- **THEN** the vitest test's entry has `"ms": 250` and the Cargo test's entry has no `ms`

### Requirement: A vitest or jest suite with no test files passes
`sj test` SHALL run vitest and jest with `--passWithNoTests`, so a package without test files is an empty pass, not a failed suite.

#### Scenario: RUN-024 A vitest package with no test files is an empty pass
- **WHEN** `sj test` runs a vitest suite with no test files, whose runner exits 0 with `--passWithNoTests` (and 1 without) after writing an empty report
- **THEN** the invocation includes `--passWithNoTests`, and the run passes and exits 0

### Requirement: A test file that fails to load is red in any run
When a JS runner reports that a test file failed to load (for example a missing import while the code under test is not written yet), every run, scoped to scenarios or not, SHALL record the traced tests in that file as build failures, so their scenarios show red (compile).

#### Scenario: RUN-025 A missing import records red in an unscoped run
- **WHEN** `sj test` (no scope) runs a vitest suite whose report has a file-level failure `Cannot find module './nope'` for `src/a.test.ts`, which holds `it("AUTH-001 adds")`
- **THEN** the ledger records that test with `build-failed` and ID AUTH-001, and `sj status` shows AUTH-001 as red

### Requirement: A test found by the generic reader joins its JUnit case
When a `junit` suite's report names a case after a test the generic reader found, the system
SHALL record that case's result for the test, matching the case name against the test name
when the report gives no file.

#### Scenario: RUN-026 A Go test's result is read from its report
- **WHEN** `sj test PAY-001` runs a junit suite whose command writes a report with a passing case named `TestRefund` (classname `example.com/pay`, no file attribute), and `pay/refund_test.go` has `// spec: PAY-001` above `func TestRefund(t *testing.T) {`
- **THEN** the run records PAY-001 as passed by test `pay/refund_test.go::TestRefund`

### Requirement: The summary says when parametrised cases were folded
When a JUnit-reporting suite reports several cases for one traced test (`it.each`,
`test.each`, pytest `parametrize`), `sj test` SHALL count that test once and SHALL add
`(<n> runner cases: each .each/parametrize test counts once)` to the summary line, where
`<n>` is the number of cases the runners reported. When no case was folded the summary
SHALL stay as it is. `sj test --json` SHALL carry the number of runner cases as `cases`.

#### Scenario: RUN-050 Folded .each cases are explained in the summary
- **WHEN** a vitest suite reports three passing cases of `it.each([1, 2, 3])("RUN-900 adds %i")` and one other passing test
- **THEN** `sj test` prints `test: pass — 2 passed (4 runner cases: each .each/parametrize test counts once)`

#### Scenario: RUN-051 JSON output carries the runner's case count
- **WHEN** `sj test --json` runs the same suite
- **THEN** the JSON object has `"passed": 2` and `"cases": 4`

### Requirement: A scenario run builds only its tests' Cargo targets
When `sj test <ID>` runs a Cargo suite and every test mapped to the scenario is in an
integration-test target of one package (`<package>/tests/<name>.rs`,
`<package>/tests/<name>/main.rs`, or a `[[test]]` the package's `Cargo.toml` declares, by its
declared `name`), it SHALL build and run only those targets, as
`cargo test -p <package> --test <name>` for each target. A file under `tests/` is not such a target when the package sets `autotests = false` and
does not declare it. When any mapped test is in another
kind of target (a unit test under `src/`, a bench or an example), or the mapped tests are in
more than one package, it SHALL build the whole workspace as before.

#### Scenario: RUN-027 A broken unrelated test file doesn't stop a scenario run
- **WHEN** package `app` has `tests/a.rs` with passing test `foo_001_adds`, mapped to FOO-001, and `tests/b.rs`, which does not compile, and `sj test FOO-001` runs
- **THEN** the run passes, reports `foo_001_adds` as passed, and reports no build failure

#### Scenario: RUN-028 Tests in two targets of one package both run
- **WHEN** package `app` has passing test `foo_001_adds` in `tests/a.rs` and passing test `foo_001_subtracts` in `tests/c/main.rs`, both mapped to FOO-001, and `tests/b.rs`, which does not compile, and `sj test FOO-001` runs
- **THEN** the run passes and reports both `foo_001_adds` and `foo_001_subtracts` as passed

#### Scenario: RUN-031 A declared test target is built by its declared name
- **WHEN** package `app`'s `Cargo.toml` declares `[[test]]` with `name = "integration"` and `path = "checks/all.rs"`, FOO-001 maps to passing test `foo_001_adds` in `checks/all.rs`, `tests/b.rs` does not compile, and `sj test FOO-001` runs
- **THEN** the run passes and reports `foo_001_adds` as passed

### Requirement: A target-scoped Cargo run records only the scenarios its targets hold
When a scenario-scoped Cargo run builds only some integration-test targets (`--test <name>`), each
ledger record of a test in that run SHALL carry only the IDs of scenarios mapped to a test of that
name in the files of the scenario being run. A scenario whose same-named test lives only in other
files SHALL NOT get a record from that run. A run that builds the whole workspace SHALL record the
IDs as before.

#### Scenario: RUN-052 A same-named test in another binary doesn't record for its scenario
- **WHEN** package `app` has test `works` in `tests/a.rs`, mapped to AUTO-007, and test `works` in `tests/b.rs`, mapped to AUTO-008, and `sj test AUTO-008` runs only `--test b`
- **THEN** the run's ledger record for `works` has ids `["AUTO-008"]`, and no record of that run names AUTO-007

### Requirement: sj test --affected runs what the branch's changes could break
`sj test --affected [--base <ref>]` SHALL take the files changed since the merge-base with the
base branch (`--base`, else the default `sj next` uses), committed, uncommitted or untracked, and
run, in each configured suite:
- for a Cargo suite, `cargo test` with `-p <member>` for each workspace member that holds a changed
  file and each member that depends on one of them, directly or through other members; or with
  `--workspace` when a changed file is the workspace's root `Cargo.toml` or `Cargo.lock`, a
  `rust-toolchain` or `rust-toolchain.toml` file at its root, or under its root `.cargo/`;
- for any other suite, the whole suite when a changed file is in its package, and nothing
  otherwise.
It SHALL print `affected: <names>` before the results, naming the Cargo members in name order (or
`workspace`) and the other suites as `<package>:<runner>`, joined with `, `. When nothing is
affected it SHALL print `test: nothing affected since <base>`, run nothing, write no ledger
record and exit 0. With `--json` it SHALL print neither line: the JSON output SHALL have an
`affected` array of the same names, empty when nothing is affected. Only suites `specjutsu.toml`
configures count: with no Cargo suite, no Cargo member is looked for. `--affected` SHALL NOT be
given with a scope.

#### Scenario: RUN-053 A changed crate runs with its dependents
- **WHEN** a Cargo workspace has members `core`, `cli` (depends on `core`) and `web`, and `core/src/lib.rs` changed since the merge-base without being committed, and `sj test --affected` runs
- **THEN** it prints `affected: cli, core`, the tests of `core` and `cli` run, and no test of `web` runs

#### Scenario: RUN-054 A root lock file change runs the workspace
- **WHEN** only `Cargo.lock` changed since the merge-base and `sj test --affected` runs
- **THEN** it prints `affected: workspace` and the tests of `core`, `cli` and `web` run

#### Scenario: RUN-055 Another runner's suite runs only when its package changed
- **WHEN** `specjutsu.toml` has packages `app` and `site`, each with a non-Cargo suite and no Cargo suite, the repository root also has a `Cargo.toml`, a file under `app/` changed, and `sj test --affected` runs
- **THEN** it prints exactly `affected: app:<runner>` with `app`'s runner, `app`'s suite runs and `site`'s does not

#### Scenario: RUN-056 Nothing changed runs nothing
- **WHEN** no file changed since the merge-base with `main`, and `sj test --affected` runs
- **THEN** it prints `test: nothing affected since main`, runs no test, writes no ledger record and exits 0; with `--json` it prints a JSON document whose `affected` is `[]`, and exits 0

#### Scenario: RUN-057 The JSON output lists what is affected
- **WHEN** `core/src/lib.rs` changed in the workspace of RUN-053, and `sj test --affected --json` runs
- **THEN** stdout is one JSON document whose `affected` is `["cli", "core"]`, and no `affected:` line is printed

### Requirement: A scenario run builds the target that owns a test module
When a mapped test's file is under `<package>/tests/<target>/` and
`<package>/tests/<target>/main.rs` exists, `sj test <ID>` SHALL treat the file as part of the
integration-test target `<target>` and build and run it as `cargo test -p <package> --test <target>`.

#### Scenario: RUN-058 A test in a module of a test target runs with that target
- **WHEN** package `app` has `tests/it/main.rs` declaring `mod math;`, passing test `foo_001_adds` in `tests/it/math.rs` mapped to FOO-001, and `tests/b.rs`, which does not compile, and `sj test FOO-001` runs
- **THEN** the run passes, reports `foo_001_adds` as passed, and reports no build failure

### Requirement: sj test runs with test files that aren't UTF-8
`sj test` SHALL find and run the tests of a file that isn't valid UTF-8 as `sj trace` finds them. In a
Cargo project, a `.rs` file that isn't valid UTF-8 SHALL NOT stop the run, and one that can't be read
SHALL stop it with exit 2 and an error that names the file.

#### Scenario: RUN-059 A test in a file that isn't UTF-8 runs by its scenario ID
- **WHEN** a vitest suite's `tests/a.test.ts` has a comment with the byte E9 above `test('MATH-001 adds', …)`, the test passes, and `sj test MATH-001` runs
- **THEN** that test runs, the summary counts 1 passed, and it exits 0

#### Scenario: RUN-060 A Rust file that isn't UTF-8 doesn't stop a Cargo run
- **WHEN** a Cargo project has a passing `math_001_adds` in `tests/a.rs` and a file `old/notes.rs`, part of no target, whose comment has the byte E9, and `sj test MATH-001` runs
- **THEN** the test runs, the summary counts 1 passed, and it exits 0

#### Scenario: RUN-061 A Rust file that can't be read is named
- **WHEN** a Cargo project has a passing `math_001_adds` in `tests/a.rs` and a file `old/notes.rs` that can't be read, as in TRACE-043, and `sj test MATH-001` runs
- **THEN** it exits 2, stderr says `cannot read old/notes.rs`, and no test runs

### Requirement: sj test applies a cargo suite's env
`sj test` SHALL build and run Cargo tests with the `env` of the `cargo` suites added to its own
environment, the suite's value winning.

#### Scenario: RUN-062 The build and the tests get the cargo suite's env
- **WHEN** the `cargo` suite has `env = { GREETING = "hi" }`, a test asserts that both `env!("GREETING")` and `std::env::var("GREETING")` are `hi`, and `sj test` runs with `GREETING=outer` set
- **THEN** that test passes and `sj test` exits 0

### Requirement: A Cargo scenario run fails when it loses a selected test's result
A test that `sj test <ID>` selects from a Cargo suite is lost when it reported no result and a
test binary of the run stopped before printing its result line, whether or not that binary held
the test. Tests with the same name in
different files SHALL each need a result of their own. A run with a lost test SHALL fail: it exits
1, prints `lost    <name> (<IDs>): no result, a test binary stopped early` for each, and `--json`
lists them in a `lost` array of `name` and `ids`, left out when empty. The ledger SHALL record each
lost test as `failed`, under its function name, after the run's other records. A test binary that stops early SHALL NOT fail a
run that lost no selected test's result.

#### Scenario: RUN-063 An aborting test fails a scenario run
- **WHEN** FOO-001 maps to passing test `foo_001_adds` in `tests/a.rs` and to `foo_001_aborts` in `tests/b.rs`, which calls `std::process::abort`, and `sj test FOO-001` runs
- **THEN** it exits 1, the summary says `test: fail`, and it prints `lost    foo_001_aborts (FOO-001): no result, a test binary stopped early`
- **AND** `sj test FOO-001 --json` has `"pass": false` and a `lost` entry with `"name": "foo_001_aborts"`

#### Scenario: RUN-064 A passing test with the same name doesn't stand in for a lost one
- **WHEN** FOO-001 maps to passing test `foo_001_adds` in `tests/a.rs` and to a test also named `foo_001_adds` in `tests/b.rs`, which calls `std::process::abort`, and `sj test FOO-001` runs
- **THEN** it exits 1 and lists `foo_001_adds` as lost

#### Scenario: RUN-065 A test that exits the process is lost although cargo succeeds
- **WHEN** FOO-001 maps to test `foo_001_quits`, which calls `std::process::exit(0)`, and `sj test FOO-001` runs
- **THEN** it exits 1 and lists `foo_001_quits` as lost

#### Scenario: RUN-066 A crash that loses no selected result doesn't fail the run
- **WHEN** FOO-001 maps to passing unit test `foo_001_adds` in `src/lib.rs`, `tests/z.rs` has `xfoo_001_adds`, which maps to no scenario and calls `std::process::abort`, and `sj test FOO-001` runs
- **THEN** the run passes and reports only `foo_001_adds`
- **AND** `sj test FOO-001 --json` has no `lost` key

#### Scenario: RUN-077 A lost test leaves its scenario red in the ledger
- **WHEN** FOO-001 maps to passing test `foo_001_adds` in `tests/a.rs` and to `foo_001_aborts` in `tests/b.rs`, which calls `std::process::abort`, and `sj test FOO-001` runs
- **THEN** the ledger holds a `failed` record for FOO-001 from `foo_001_aborts`, and `sj ledger FOO-001` reports latest failed

#### Scenario: RUN-078 A lost Cargo test is reported in a project with another runner
- **WHEN** a project has a Cargo suite and a `junit` suite, FOO-001 maps to Cargo test `foo_001_aborts`, which calls `std::process::abort`, and `sj test FOO-001` runs
- **THEN** it exits 1, prints the `lost` line for `foo_001_aborts`, and the ledger holds a `failed` record for FOO-001 from it

### Requirement: A scenario run that ran none of its tests is not a pass
When `sj test <ID>` runs a suite for the scenario and that suite reports none of the
scenario's mapped tests there as passed or failed, the run SHALL NOT pass. It SHALL exit 1 and
print `no test of <ID> ran in <package>:<runner>`, and `sj test --json` SHALL list each such
suite under `not_run`. A suite that failed to build, had a hook failure or lost a test's result is reported as
that instead: it gets no `no test of` line and isn't in `not_run`. A mapped test the runner reports as skipped SHALL still be recorded as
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

#### Scenario: RUN-079 A lost test is reported as lost, not as not run
- **WHEN** the only test mapped to AUTH-001, `auth_001_aborts`, calls `std::process::abort`, and `sj test AUTH-001` runs
- **THEN** it exits 1 and prints `lost    auth_001_aborts (AUTH-001): no result, a test binary stopped early`, and no `no test of` line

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

#### Scenario: RUN-085 A runner rooted below the package still joins
- **WHEN** the suite's globs are `app/src/**/*.test.ts`, `app/a.test.ts` and `a.test.ts` also exist, a vitest report has `AUTH-001 adds` failed and a failed file hook in `a.test.ts`, and `sj test AUTH-001` runs
- **THEN** it exits 1, prints the hook's failure, and records `build-failed` for `app/src/a.test.ts::AUTH-001 adds`

#### Scenario: RUN-086 The report's other names show the runner's root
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

#### Scenario: RUN-090 A scoped run's file is preferred on a tie
- **WHEN** `app/a.test.ts` and `app/src/a.test.ts`, holding `AUTH-001 adds`, are in the suite, a vitest report has only `AUTH-001 adds` passed in `a.test.ts`, and `sj test AUTH-001` runs
- **THEN** it exits 0 and records `passed` for `app/src/a.test.ts::AUTH-001 adds`

#### Scenario: RUN-091 A tie goes to the file nearest the package folder
- **WHEN** `app/src/a.test.ts`, holding only dynamic tests, and `app/src/sub/a.test.ts`, holding `AUTH-001 adds`, are in the suite with no `app/a.test.ts`, a vitest report has only `AUTH-001 adds` failed in `a.test.ts`, and `sj test` runs
- **THEN** it exits 1 and writes no ledger record of `app/src/sub/a.test.ts::AUTH-001 adds`

#### Scenario: RUN-092 Files equally near both take the name
- **WHEN** `app/x/a.test.ts`, holding `AUTH-001 adds`, and `app/y/a.test.ts` are in the suite, a vitest report has only `AUTH-001 adds` passed in `a.test.ts`, and `sj test` runs
- **THEN** it exits 0 and records `passed` for `app/x/a.test.ts::AUTH-001 adds`

### Requirement: A package scope runs only that package's Cargo members
When a scope is a configured package path with a `cargo` suite, or `<package>:cargo`, the Cargo run SHALL test only the workspace members in that package. A member SHALL belong to the package with the longest path holding its folder, among the packages that have a `cargo` suite. When the package holds no member, `sj test` SHALL report it and exit 2 without running any suite. The Cargo run of a package scope SHALL be listed as `<package>:cargo` after that package, with or without another runner's suites. A `<package>:<runner>` scope that names no configured package, or a runner the package has no suite of, SHALL exit 2 without running a test.

#### Scenario: RUN-102 A package path runs only its members beside another runner
- **WHEN** members `crates/x` and `crates/y` (which depends on `crates/x`) each have one passing test and are packages with a `cargo` suite, the project also has a `vitest` suite, and `sj test crates/x --json` runs
- **THEN** `passed` is 1, and `suites` names only `crates/x:cargo`

#### Scenario: RUN-103 A package path runs its members in a Cargo-only project
- **WHEN** in the project of RUN-102 without the `vitest` suite, `sj test crates/y --json` runs
- **THEN** it exits 0, `passed` is 1, and `suites` names only `crates/y:cargo`

#### Scenario: RUN-104 A cargo suite scope runs only that package's members
- **WHEN** in the project of RUN-102, `sj test crates/y:cargo --json` runs
- **THEN** `passed` is 1, and `suites` names only `crates/y:cargo`

#### Scenario: RUN-105 The root package leaves out members of another package
- **WHEN** the root is both a member and package `.`, member `x` is package `x`, each has a `cargo` suite and one passing test, and `sj test .` runs
- **THEN** it reports 1 test passed, not 2

#### Scenario: RUN-106 A package that holds no member is an error
- **WHEN** package `tools` has a `vitest` suite and then a `cargo` suite, no workspace member is in it, and `sj test tools` runs
- **THEN** it exits 2, names `tools` as holding no Cargo member, and runs neither suite

#### Scenario: RUN-107 A cargo suite scope narrows a Cargo-only project
- **WHEN** in the project of RUN-102 without the `vitest` suite, `sj test crates/y:cargo --json` runs
- **THEN** `passed` is 1, and `suites` names only `crates/y:cargo`

#### Scenario: RUN-108 A package runs every member in it
- **WHEN** package `crates` with a `cargo` suite holds members `crates/a` and `crates/b`, member `other` is outside it, each has one passing test, and `sj test crates` runs
- **THEN** it reports 2 tests passed, not 3

#### Scenario: RUN-109 A package without a cargo suite owns no member
- **WHEN** the root member is in package `.` with a `cargo` suite, member `web/native` is under package `web`, which has only a `vitest` suite, member `x` is package `x` with a `cargo` suite, each member has one passing test, and `sj test .` runs
- **THEN** it reports 2 tests passed, not 3

#### Scenario: RUN-110 An unknown suite scope is an error in a Cargo-only project
- **WHEN** in the project of RUN-102 without the `vitest` suite, `sj test nope:cargo` or `sj test crates/x:vitest` runs
- **THEN** it exits 2 and runs no test
