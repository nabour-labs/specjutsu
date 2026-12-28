## ADDED Requirements

### Requirement: A scenario's latest result comes from all its tests
A scenario's latest result SHALL be the worst of the current results of its tests: `failed`,
then `build-failed`, then `passed`, then `ignored`. A test is known by the path its records
carry. Its current result is that of the newest run that recorded it, and when one run holds
several records of one path, the worst of them.
A run that ran a scenario whole SHALL replace all of that scenario's results, so a test it did
not run, such as a renamed or deleted one, no longer counts. A run that did not SHALL replace
only the results of the tests it ran. A later result of a test with the same function name
SHALL replace a `build-failed` record that names a test by that name alone.

A record's optional `whole` list SHALL name the scenarios its run ran whole. A run is whole
for a scenario when it ran the scenario's full set of tests, `sj` reports it passed, and it
lost no result: the runner exited successfully, or every test the run selected reported one.
The list SHALL be absent for an unscoped `sj test` that was whole, for `sj gate`, and for
every record written before this rule. It SHALL hold the one ID for a whole `sj test <ID>` or
`sj verify` run, and SHALL be empty for every other run: one with `--affected`, a package or a
suite, or one that was not whole. After `sj ids rebase` renumbers a test, the old ID in
`whole` SHALL be read as the new one. The ledger format version SHALL NOT change.

#### Scenario: LEDGER-032 A failing test outranks the tests recorded after it
- **WHEN** one run records, from a different test each, AUTH-007 `failed`, `passed`, `passed`, in that order, AUTH-008 `build-failed`, `passed`, and AUTH-009 `failed`, `build-failed`, and records AUTH-010 `failed` then `passed` from one test path
- **THEN** `sj ledger` reports AUTH-007 latest failed, AUTH-008 latest build-failed, and AUTH-009 and AUTH-010 latest failed

#### Scenario: LEDGER-033 A passing test outranks an ignored one
- **WHEN** one run records AUTH-007 `passed` then `ignored`, from two tests, and AUTH-008 `ignored` only
- **THEN** `sj ledger` reports AUTH-007 latest passed and AUTH-008 latest ignored

#### Scenario: LEDGER-034 A run with a failing test proves nothing
- **WHEN** the ledger holds a `failed` record for AUTH-007 on tree A, then one run on tree B with a `failed` and a `passed` record for it from two tests
- **THEN** `sj ledger AUTH-007` prints `open    AUTH-007  latest failed`, and `sj ledger --json` has `"proven": false` in its entry
- **AND** AUTH-008, with a `failed` and a `passed` record from two tests in one run on tree A, then a run with `"whole": []` on tree B holding only an `ignored` record of the failed test, is latest passed and not proven

#### Scenario: LEDGER-035 A run of another scenario keeps a failing test it didn't run
- **WHEN** AUTH-007 has a failing test of its own and a passing test it shares with AUTH-008, `sj test AUTH-007` runs, and then `sj test AUTH-008` runs, which runs only the shared test
- **THEN** `sj ledger AUTH-007` reports latest failed

#### Scenario: LEDGER-036 [keep] A whole run drops a test it no longer ran
- **WHEN** the ledger holds a `failed` record for AUTH-007 from test `auth_007_old` on tree A, then a run on tree B with no `whole` and one `passed` record, from `auth_007_new`
- **THEN** `sj ledger AUTH-007` reports AUTH-007 proven, latest passed

#### Scenario: LEDGER-037 sj test records what each run ran whole
- **WHEN** `sj test`, `sj test AUTH-007`, `sj verify`, `sj test --affected`, `sj test <package>` and `sj test <package>:cargo` each run AUTH-007's passing test
- **THEN** the records of the first have no `whole`, of the second and third `"whole": ["AUTH-007"]`, and of the other three `"whole": []`
- **AND** once the test fails, the records of `sj test` and `sj test AUTH-007` have `"whole": []`

#### Scenario: LEDGER-038 [keep] A later result replaces a build failure recorded by name
- **WHEN** the ledger holds a `build-failed` record for MATH-001 from `math_001_adds`, then a run with `"whole": []` and a `passed` record from `mult::math_001_adds`
- **THEN** `sj ledger MATH-001` reports latest passed

#### Scenario: LEDGER-039 A run where a suite did not build is not whole
- **WHEN** a project has two suites, one of which fails to build, and `sj test` runs
- **THEN** every record of the run has `"whole": []`

#### Scenario: LEDGER-040 [keep] A renumber keeps a run whole for the new ID
- **WHEN** the ledger holds a `failed` record for MATH-002 from `mult::tests::math_002_multiplies`, then a run with `"whole": ["MATH-002"]` and a `passed` record from `mult::math_002_multiplies`, and `sj ids rebase` renumbers MATH-002 to MATH-003 for the test in `tests/it/mult.rs`
- **THEN** `sj ledger MATH-003` reports latest passed

#### Scenario: LEDGER-041 A run that lost a test's result is not whole
- **WHEN** AUTH-007 has a test that fails and a passing one with another name in another test binary, `sj test AUTH-007` runs, the failing test is changed to abort its process, and `sj test AUTH-007` runs again
- **THEN** the second run's records have `"whole": []`, and `sj ledger AUTH-007` reports latest failed

#### Scenario: LEDGER-042 A passing run stays whole when its filter matched another failing test
- **WHEN** AUTH-007's test is `adds`, marked `// spec: AUTH-007`, a failing test `adds_badly` with no ID is in the same file, and `sj test AUTH-007` passes
- **THEN** its records have `"whole": ["AUTH-007"]`

#### Scenario: LEDGER-043 [keep] A gate proof drops a test that is gone
- **WHEN** the ledger holds a `failed` record for AUTH-006 from test `auth_006_old`, which no longer exists, and `sj gate --base main` proves AUTH-006 `red:assert`
- **THEN** `sj ledger AUTH-006` reports AUTH-006 proven, latest passed

## MODIFIED Requirements

### Requirement: The ledger reports red-before-green per scenario
`sj ledger` SHALL report, for each scenario ID in the ledger, its latest result and whether red-before-green is proven. Records that share a run ID and a tree hash are one run. It is proven when a run with a `failed` or `build-failed` record for the scenario comes before a run that holds a `passed` record for it and leaves its latest result `passed`, on a different tree hash. `sj ledger ID` SHALL report only that scenario.

#### Scenario: LEDGER-008 Red then green on different trees is proven
- **WHEN** the ledger holds a `failed` record for AUTH-003 on tree A and a later `passed` record for AUTH-003 on tree B
- **THEN** `sj ledger AUTH-003` reports AUTH-003 as red-before-green proven, latest result passed

#### Scenario: LEDGER-009 Green only, or green before red, is not proven
- **WHEN** the ledger holds only `passed` records for AUTH-004, and for AUTH-005 a `passed` record followed by a later `failed` one
- **THEN** `sj ledger` reports neither AUTH-004 nor AUTH-005 as proven
- **AND** reports AUTH-005's latest result as failed

#### Scenario: LEDGER-010 Red and green on the same tree is not proven
- **WHEN** the ledger holds a `failed` and a later `passed` record for AUTH-006, both on the same tree hash
- **THEN** `sj ledger` does not report AUTH-006 as proven

#### Scenario: LEDGER-011 sj ledger supports JSON
- **WHEN** `sj ledger --json` runs
- **THEN** stdout is one JSON object with an entry per scenario holding its latest result and proven flag
