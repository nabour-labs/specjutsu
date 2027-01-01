## ADDED Requirements

### Requirement: sj coverage map gives cargo suites one shared env
`sj coverage map` SHALL run the `coverage` command of a `cargo` suite with the `env` of all the
`cargo` suites added to its own environment, the suites' value winning. The `coverage` command of
a suite of another runner SHALL get only that suite's `env`.

#### Scenario: DRIFT-016 A cargo coverage command gets another cargo suite's env
- **WHEN** package `.` has a `cargo` suite without `env` and a `vitest` suite without `env`, each with a `coverage` command and a scenario's test, package `other` has a `cargo` suite with `env = { GREETING = "hi" }`, and `sj coverage map` runs with `GREETING=outer` set
- **THEN** the `coverage` command of the `cargo` suite in `.` runs with `GREETING=hi`
- **AND** the `coverage` command of the `vitest` suite runs with `GREETING=outer`
