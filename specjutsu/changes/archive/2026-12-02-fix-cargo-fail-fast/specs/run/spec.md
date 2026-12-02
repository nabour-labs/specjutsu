## ADDED Requirements

### Requirement: A Cargo run continues past a failing test binary
`sj test` SHALL run every selected Cargo test binary even when an earlier one fails, and SHALL report the failures of all of them. A failing test that the scope's name filter matches but the scenario does not map to SHALL NOT fail the run.

#### Scenario: RUN-018 Failures in two test binaries are both reported
- **WHEN** a crate has `tests/a.rs` with failing test `a_fails` and `tests/z.rs` with failing test `z_fails`, and `sj test` is run
- **THEN** the run fails with `a_fails` and `z_fails` both listed as failed
- **AND** the failed count is 2

#### Scenario: RUN-019 [keep] An unmapped failure the filter also matches doesn't fail a scenario run
- **WHEN** `sj test FOO-001` is run, `foo_001_adds` passes, and `xfoo_001_adds`, which maps to no scenario, fails
- **THEN** the run passes and reports only `foo_001_adds`
