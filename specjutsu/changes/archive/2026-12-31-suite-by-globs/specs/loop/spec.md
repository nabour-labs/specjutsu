## ADDED Requirements

### Requirement: sj verify reuses a result only for the scenario it was recorded under
`sj verify` SHALL reuse a recorded result as a scenario's test only when that record carries the scenario's ID, so a sibling suite's run of the same file is not taken for the test's own.

#### Scenario: LOOP-277 A sibling suite's pass isn't reused as a test's own
- **WHEN** two `vitest` suites of package `.` each hold a CHAT-002 test, the first suite's command reports the whole package, the second's writes no report, `sj test` has run, and then `sj verify` runs
- **THEN** `sj verify` runs CHAT-002 again instead of printing `info cached CHAT-002`, and fails with `build-failed CHAT-002`
