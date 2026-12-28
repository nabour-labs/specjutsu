## ADDED Requirements

### Requirement: sj verify reports a lost test result
When a scenario's run in `sj verify` fails because it lost a test's result, `sj verify` SHALL
report a problem for each lost test, `lost <name>  <ID>`, and SHALL NOT count the scenario as
passing. It SHALL NOT reuse an earlier run for a scenario unless the run holds a passed record for
every linked test, counting tests with the same name in different files separately.

#### Scenario: LOOP-250 A lost test is a verify problem
- **WHEN** FOO-001 has a passing test and a test that calls `std::process::abort`, and `sj verify` runs
- **THEN** it is not `verify: ok` and reports the aborting test as `lost` for FOO-001

#### Scenario: LOOP-251 A run with a lost same-named test isn't reused
- **WHEN** FOO-001 maps to two tests named `foo_001_adds`, one of which calls `std::process::abort`, and `sj verify` runs twice on the same tree
- **THEN** the second `sj verify` runs the tests again and reports `foo_001_adds` as lost
