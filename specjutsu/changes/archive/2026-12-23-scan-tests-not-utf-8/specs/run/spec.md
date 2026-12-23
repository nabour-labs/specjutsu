## ADDED Requirements

### Requirement: sj test runs with test files that aren't UTF-8
`sj test` SHALL find and run the tests of a file that isn't valid UTF-8 as `sj trace` finds them. In a
Cargo project, a `.rs` file that isn't valid UTF-8 SHALL NOT stop the run, and one that can't be read
SHALL stop it with exit 2 and an error that names the file.

#### Scenario: RUN-059 A test in a file that isn't UTF-8 runs by its scenario ID
- **WHEN** a vitest suite's `tests/a.test.ts` has a comment with the byte E9 above `test('MATH-001 adds', …)`, the test passes, and `sj test MATH-001` runs
- **THEN** that test runs, the summary counts 1 passed, and it exits 0

#### Scenario: RUN-060 A Rust file that isn't UTF-8 doesn't stop a Cargo run
- **WHEN** a Cargo project has a passing `math_001_adds` in `tests/a.rs` and a file `old/notes.rs`, part of no target, whose comment has the byte E9, and `sj test MATH-001` runs
- **THEN** the test runs, the summary counts 1 passed, and it exits 0

#### Scenario: RUN-061 A Rust file that can't be read is named
- **WHEN** a Cargo project has a passing `math_001_adds` in `tests/a.rs` and a file `old/notes.rs` that can't be read, as in TRACE-043, and `sj test MATH-001` runs
- **THEN** it exits 2, stderr says `cannot read old/notes.rs`, and no test runs
