## ADDED Requirements

### Requirement: Records keep the test's time
When the runner reports how long a test took, its ledger record SHALL hold that time in whole
milliseconds as `ms`. A record SHALL have no `ms` when the runner reports none, such as a Cargo
test or a `build-failed` record. Records without `ms` SHALL still be read.

#### Scenario: LEDGER-016 A JUnit test's time is recorded
- **WHEN** `sj test` runs a vitest suite whose JUnit report gives test `auto_007 holds the window` a `time` of `31.204`
- **THEN** that test's ledger record has `"ms": 31204`

#### Scenario: LEDGER-017 [keep] A Cargo test has no time, and old records still load
- **WHEN** `sj test` runs a Cargo test, and the ledger also holds a record written before this change, with no `ms`
- **THEN** the new Cargo record has no `ms` field, and `sj ledger` reads both records
