## ADDED Requirements

### Requirement: The scan reads every test file it matches
Wherever it looks for tests in the working tree, the system SHALL read a test file that isn't valid
UTF-8 as it reads one of a commit: decoded with replacement characters, so the same bytes give the
same tests on both sides. When a test file it matches is there but can't be read, the command SHALL
stop with exit 2 and an error that names the file, never go on as if it held no test;
`sj migrate --write` SHALL warn instead, since it scans after its work is done, `sj watch` SHALL print
the error and go on, and the pre-edit hook SHALL give it as a reason (ADAPT-132). A file that is gone
when the scan comes to read it SHALL count as absent.

#### Scenario: TRACE-042 Tests in a file that isn't UTF-8 are found
- **WHEN** a cargo suite's `tests/a.rs` has the comment `// caf` followed by the byte E9 above `fn math_001_adds()`, a vitest suite's `tests/b.test.ts` has the same comment above `test('MATH-002 multiplies', …)`, and `sj trace` runs
- **THEN** it exits 0 and prints `trace: 2 mapped, 0 gaps, 0 orphans, 0 without ID`

#### Scenario: TRACE-043 A test file that can't be read stops the command
- **WHEN** a vitest suite's `tests/a.test.ts`, which holds the test `MATH-001 adds`, has no read permission (on Windows: another process holds it open without sharing it), and `sj trace`, `sj test MATH-001` and `sj gate --base main` run
- **THEN** each exits 2, stderr says `cannot read tests/a.test.ts`, and none prints a `trace:`, `test:` or `gate:` line

#### Scenario: TRACE-044 [keep] No test is found in a UTF-16 file
- **WHEN** a vitest suite's `tests/a.test.ts` holds `test('MATH-001 adds', …)` in UTF-16 with a byte order mark, and `sj trace` runs
- **THEN** it exits 0 and lists `gap     MATH-001 Adds`

#### Scenario: TRACE-045 A test file deleted during the scan counts as absent
- **WHEN** the reader of the working tree's test files is given `tests/a.test.ts`, which is no longer there
- **THEN** it returns nothing, and no error, which both scans of the working tree take for a file with no tests
