## ADDED Requirements

### Requirement: The gate judges tests in files that aren't UTF-8
`sj gate` SHALL count, run and compare a scenario's tests in a branch's file that isn't valid UTF-8 as
in any other file, the check for untouched tests included.

#### Scenario: GATE-219 A scenario tested in a file that isn't UTF-8 is proven
- **WHEN** a branch adds `MATH-002 Multiplies` in an open change with its code, its only test is in a vitest suite's `tests/b.test.ts`, which has a comment with the byte E9, that test fails on `main`'s code and passes on the branch's, and `sj gate --base main` runs
- **THEN** it exits 0 and says `1 scenario proven`

#### Scenario: GATE-220 An untouched test in a file that isn't UTF-8 is recognised
- **WHEN** `main` has `MATH-001` with the test `MATH-001 adds` in a vitest suite's `tests/a.test.ts`, which has a comment with the byte E9, a branch modifies the scenario, leaves that file as it is and adds the test `MATH-001 adds negatives` in `tests/c.test.ts`, which fails on `main`'s code and passes on the branch's, and `sj gate --base main` runs
- **THEN** it exits 0 and prints `info    green-on-base MATH-001 MATH-001 adds (untouched; MATH-001 is proven by MATH-001 adds negatives)`

### Requirement: The audit stops at a branch's file it can't read
When a test file the branch changed is there but can't be read, `sj audit` SHALL stop with exit 2 and
an error that names the file, never go on as if the branch had deleted it or had not added it. With
`--registry` that SHALL hold for a manifest too. Another file that can't be read SHALL NOT stop it. A
path that now holds a folder, or lies under one the branch replaced with a file, SHALL count as
deleted.

#### Scenario: GATE-225 The audit names a branch's file it can't read
- **WHEN** `main` has `tests/a.test.ts` with one test, one branch edits that file, a second adds `tests/n.test.ts` whose only test asserts nothing, a third adds a dependency to `package.json`, the edited or added file can't be read, as in TRACE-043, and `sj audit --base main` runs on the first two and `sj audit --base main --registry` on the third
- **THEN** each exits 2, stderr says `cannot read` and names that file, and stdout has no `audit:` line and no `removed-test`

#### Scenario: GATE-226 [keep] A test folder replaced by a file is still reported
- **WHEN** `main`'s `tests/unit/a.rs` has one test, `math_001_adds`, a branch replaces the folder `tests/unit` with a file `tests/unit`, and `sj audit --base main` runs
- **THEN** it exits 1 with `removed-test` for `tests/unit/a.rs` and `math_001_adds` as its only problem

#### Scenario: GATE-227 [keep] An unreadable file that is no test doesn't stop the audit
- **WHEN** a branch adds `notes.md` and leaves an untracked `data.db` in the project's folder, `data.db` can't be read, as in TRACE-043, and `sj audit --base main` runs
- **THEN** it prints `audit: clean` and exits 0
