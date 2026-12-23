## MODIFIED Requirements

### Requirement: An unreadable base file is never taken for an absent one
When a file the base has can't be read from git, `sj audit`, `sj gate`, `sj verify` and
`sj ids rebase` SHALL stop with an environment error that names its path, never go on as if the base
didn't have it. A path the base doesn't have SHALL count as absent, and so SHALL a submodule
when these commands read the files of the base or of another commit, whatever globs match its path. Only reading decides: a file that isn't UTF-8 or isn't valid TOML is not an unreadable one.

#### Scenario: GATE-209 The audit stops at a base file it can't read
- **WHEN** a branch cuts the test in `tests/a.rs` from 2 assertions to 1 and adds a dependency to `Cargo.toml`, and `sj audit --base main` runs with only the git object of `main`'s `tests/a.rs` missing, and `sj audit --base main --registry` with only that of `main`'s `Cargo.toml` missing
- **THEN** each run exits 2, stderr names the file it could not read (`tests/a.rs`, then `Cargo.toml`), and stdout has no `audit:` line

#### Scenario: GATE-210 An unreadable specjutsu.toml on the base is an environment error
- **WHEN** a branch moves the spec root from `myspecs` to `other` and adds `MATH-002` in an open change, `main` then adds a comment to its `specjutsu.toml` (`spec_root = "myspecs"`) and its own `MATH-002` in `myspecs/specs/math/spec.md`, the git object of `main`'s `specjutsu.toml` is missing, and `sj ids rebase --base main --dry-run`, `sj gate --base main` and `sj verify --base main` run
- **THEN** each exits 2 and says on stderr that reading `specjutsu.toml` failed, and none prints `0 clashes`, a `gate:` line or a `verify:` line

#### Scenario: GATE-211 Files the base doesn't have are not errors
- **WHEN** `main` has no `specjutsu.toml`, its specs in `openspec/` and a submodule at `vendor`, a branch adds `specjutsu.toml` with `spec_root = "specs-new"`, moves `openspec` to `specs-new`, adds `tests/new.rs` with a test that has no assertion and moves the submodule to another commit, and `sj audit --base main` and `sj gate --base main` run
- **THEN** the audit exits 1 with `assertion-free-test` for `tests/new.rs` as its only problem, and the gate exits 1 with that as its only failure: it finds no scenario added or changed

#### Scenario: GATE-212 A base file that isn't UTF-8 or valid TOML is still read
- **WHEN** `main`'s `tests/a.rs` has a byte that isn't UTF-8 and a test with 2 assertions, `main`'s `specjutsu.toml` is the line `schema = `, its specs are in `specjutsu/`, a branch makes `tests/a.rs` UTF-8 with 1 assertion in that test, repairs `specjutsu.toml` with `spec_root = "other"` and moves `specjutsu` to `other`, and `sj audit --base main` and `sj gate --base main` run
- **THEN** each exits 1 with `weakened-test` for `tests/a.rs` (`2 → 1 assertions`) as its only problem

#### Scenario: GATE-213 A submodule that a suite's tests glob matches is skipped
- **WHEN** `main` has a submodule at `tests/vendor`, whose commit this repository doesn't have, a vitest suite has `tests = ["tests/**"]`, a branch only adds `notes.md`, and `sj gate --base main` runs; and when the branch then adds `MATH-002 Multiplies` in an open change, `main` adds its own `MATH-002 Subtracts`, and `sj ids rebase --base main --dry-run` runs
- **THEN** the gate exits 0, and the rebase exits 1 and prints `would renumber MATH-002 to MATH-003 (Multiplies)`

#### Scenario: GATE-214 The test-drift check skips a submodule
- **WHEN** `main` has a submodule at `tests/js/vendor`, which a vitest suite's `tests = ["tests/js/**"]` matches, a branch adds `MATH-002` in an open change with a cargo test in a `test(MATH-002): red` commit and its code in a `feat(MATH-002): green` commit, a second `test(MATH-002): red` commit only moves the submodule to another commit, a `chore: bump` commit moves it once more, and `sj gate --base main` runs
- **THEN** it exits 0 and prints no `test-edited` line

#### Scenario: GATE-215 [keep] An unreadable test file next to a submodule still stops the gate
- **WHEN** `main` has a test file `tests/a.test.ts` and a submodule at `tests/vendor`, both matched by a vitest suite's `tests = ["tests/**"]`, the git object of `main`'s `tests/a.test.ts` is missing, a branch only adds `notes.md`, and `sj gate --base main` runs
- **THEN** it exits 2, stderr names `tests/a.test.ts`, and stdout has no `gate:` line
