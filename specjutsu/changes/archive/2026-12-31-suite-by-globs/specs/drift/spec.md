## ADDED Requirements

### Requirement: The coverage map uses the suite that owns a test
Where a package has several suites of one runner, `sj coverage map` SHALL run a test under the `coverage` command of the suite whose globs matched its file.

#### Scenario: DRIFT-015 A second suite's coverage command maps its tests
- **WHEN** two suites of one runner set different `coverage` commands, a scenario's only test is in the second, and `sj coverage map` runs
- **THEN** only the second suite's command runs for that scenario
