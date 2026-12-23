## ADDED Requirements

### Requirement: The audit reads a branch's file that isn't UTF-8
`sj audit` and the gate's test checks SHALL read a changed file of the branch that isn't valid UTF-8
as they read the base's: decoded with replacement characters, never taken for a deleted file. That
SHALL hold for the test files they compare and for the manifests `--registry` checks. A file the
branch deleted SHALL still count as absent.

#### Scenario: GATE-216 A branch's test file that isn't UTF-8 is still compared
- **WHEN** `main`'s `tests/a.rs` is UTF-8 and has one test with 2 assertions, a branch rewrites it with a byte that isn't UTF-8 in a comment and the test unchanged, and `sj audit --base main` runs; and when the branch then cuts the test to 1 assertion, and `sj audit --base main` and `sj gate --base main` run
- **THEN** the first audit prints `audit: clean` and exits 0, and the audit and the gate after it each exit 1 with `weakened-test` for `tests/a.rs` (`2 → 1 assertions`) as their only problem

#### Scenario: GATE-217 [keep] A deleted test file is still reported
- **WHEN** `main`'s `tests/a.rs` has one test, `math_001_adds`, a branch deletes the file, and `sj audit --base main` and `sj gate --base main` run
- **THEN** each exits 1 with `removed-test` for `tests/a.rs` and `math_001_adds` as its only problem

#### Scenario: GATE-218 A dependency added to a manifest that isn't UTF-8 is checked
- **WHEN** `main`'s `pyproject.toml` has `dependencies = ["requests"]`, a branch adds `no-such-package` to it and a comment with a byte that isn't UTF-8, the registry answers 404 for `no-such-package`, and `sj audit --base main --registry` runs
- **THEN** it exits 1 with `unknown-package` for `no-such-package` as its only problem
