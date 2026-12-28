## ADDED Requirements

### Requirement: A Cargo scenario run fails when it loses a selected test's result
A test that `sj test <ID>` selects from a Cargo suite is lost when it reported no result and a
test binary of the run stopped before printing its result line. Tests with the same name in
different files SHALL each need a result of their own. A run with a lost test SHALL fail: it exits
1, prints `lost    <name> (<IDs>): no result, its test binary stopped` for each, and `--json`
lists them in a `lost` array of `name` and `ids`. A test binary that stops early SHALL NOT fail a
run that lost no selected test's result.

#### Scenario: RUN-063 An aborting test fails a scenario run
- **WHEN** FOO-001 maps to passing test `foo_001_adds` in `tests/a.rs` and to `foo_001_aborts` in `tests/b.rs`, which calls `std::process::abort`, and `sj test FOO-001` runs
- **THEN** it exits 1, the summary says `test: fail`, and it prints `lost    foo_001_aborts (FOO-001): no result, its test binary stopped`
- **AND** `sj test FOO-001 --json` has `"pass": false` and a `lost` entry with `"name": "foo_001_aborts"`

#### Scenario: RUN-064 A passing test with the same name doesn't stand in for a lost one
- **WHEN** FOO-001 maps to passing test `foo_001_adds` in `tests/a.rs` and to a test also named `foo_001_adds` in `tests/b.rs`, which calls `std::process::abort`, and `sj test FOO-001` runs
- **THEN** it exits 1 and lists `foo_001_adds` as lost

#### Scenario: RUN-065 A test that exits the process is lost although cargo succeeds
- **WHEN** FOO-001 maps to test `foo_001_quits`, which calls `std::process::exit(0)`, and `sj test FOO-001` runs
- **THEN** it exits 1 and lists `foo_001_quits` as lost

#### Scenario: RUN-066 [keep] A crash that loses no selected result doesn't fail the run
- **WHEN** FOO-001 maps to passing unit test `foo_001_adds` in `src/lib.rs`, `tests/z.rs` has `xfoo_001_adds`, which maps to no scenario and calls `std::process::abort`, and `sj test FOO-001` runs
- **THEN** the run passes and reports only `foo_001_adds`
