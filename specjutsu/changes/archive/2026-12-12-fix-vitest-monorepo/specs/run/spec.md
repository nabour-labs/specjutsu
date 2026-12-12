## ADDED Requirements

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
