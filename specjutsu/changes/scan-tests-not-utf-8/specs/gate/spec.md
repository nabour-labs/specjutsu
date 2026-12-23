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
