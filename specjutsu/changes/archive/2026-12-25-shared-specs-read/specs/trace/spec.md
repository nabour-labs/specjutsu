## ADDED Requirements

### Requirement: Trace covers the shared scenarios this repo owns
`sj trace` SHALL join tests with the local scenarios and with the shared scenarios of the listed
capabilities, from `specs/` and open changes. A shared scenario of another capability SHALL be
neither a gap, nor make a test that names it an orphan. Files in the shared folder SHALL NOT be
read as tests. A shared folder that is not checked out SHALL be an environment error, never an
empty set of specs.

#### Scenario: TRACE-046 Only owned shared scenarios are gaps
- **WHEN** the shared specs have `AUTH-001` under `auth` and `BILL-001` under `billing`, the repo lists `auth`, no test names either, and `sj trace` runs
- **THEN** `AUTH-001` is a gap and no line names `BILL-001`

#### Scenario: TRACE-047 A test of a shared scenario the repo doesn't own is not an orphan
- **WHEN** the repo lists `auth` only, a test is named `bill_001_charges_once`, and `sj trace` runs
- **THEN** no orphan is reported

#### Scenario: TRACE-048 A submodule that isn't checked out stops the run
- **WHEN** `contract` is a submodule that was never initialised, and `sj trace` runs
- **THEN** it exits 2 and prints `git submodule update --init contract`

#### Scenario: TRACE-049 Tests inside the shared folder are not the repo's tests
- **WHEN** `contract/tests/a.rs` has a test named `auth_001_expired`, the repo has no test for `AUTH-001`, and `sj trace` runs
- **THEN** `AUTH-001` is a gap
