## ADDED Requirements

### Requirement: Each Cargo test has its own head result
A same-named Cargo test in another package, test target or module file SHALL NOT stand in, at
head, for a Cargo test of a scenario the change adds, modifies or implements whose file a test
target builds. When such a test shares its function name with another Cargo test of the project,
or with another result of the head run, the gate SHALL run the test's own target again by itself
and take the test's result from that run, among the results of that name the test's own file can
have printed: the one at the file's module path and those in its inline modules. When there are
several and they differ, a failed one SHALL be its result, then one that did not run. A test that
run has no such result for, or whose target Cargo refuses to run because its `required-features`
are not on, SHALL be `not-run`. A test in a file that no test target builds, such as a unit test
in `src/`, SHALL keep its result from the head run, looked up by name.

#### Scenario: GATE-314 A same-named passing test doesn't hide a failing one at head
- **WHEN** a change adds AUTH-004 with test `works` in `tests/a.rs`, which passes at head, and AUTH-005 with test `works` in `tests/b.rs`, which fails at head, and both fail their assertion on base
- **THEN** the gate fails with `failing AUTH-005 works` and reports no `failing AUTH-004`
- **AND** the same holds when the two tests are in `tests/it/a.rs` and `tests/it/b.rs`, modules of one test target
- **AND** the same holds when they are in `tests/it.rs` of two workspace packages, `crates/a` and `crates/b`
- **AND** in that two-package case, when the `cargo` suites' `env` has `CARGO_TARGET_DIR = "suite-target"`, the gate leaves no `suite-target` folder in `crates/a` or `crates/b`

#### Scenario: GATE-315 [keep] Same-named tests that all pass at head pass the gate
- **WHEN** a change adds AUTH-004 with test `works` in `tests/a.rs` and AUTH-005 with test `works` in `tests/b.rs`, and both fail their assertion on base and pass at head
- **THEN** the gate passes with `gate: pass — 2 scenarios proven (2 red:assert)`
- **AND** the gate passes with `gate: pass — 1 scenario proven (1 red:compile)` when the change adds only AUTH-004, with test `works` in `mod small` of `tests/it/auth.rs`, `mod large` of that file has a test `works` linked to no scenario, both call a function that is new on the branch, and both pass at head
- **AND** when the change adds only AUTH-004, whose test `works` in `tests/a.rs` fails its assertion on base, passes at head and then appends a line to a marker file, and a linked git worktree of the repository lies under the project root at `.claude/worktrees/x`, holding its own copy of `tests/a.rs`, the gate passes and the marker file has one line

#### Scenario: GATE-316 [keep] A unit test inside src keeps its head result
- **WHEN** a change adds AUTH-004 with test `works` in `mod tests` of `src/lib.rs`, which passes at head
- **THEN** the gate's only problem is `unverifiable AUTH-004 works (inline test; move it to tests/ so it can run on base)`, with no `not-run` or `failing` line

#### Scenario: GATE-317 A same-named passing test doesn't stand in for one that did not run
- **WHEN** a change adds AUTH-004 with test `works` in `tests/a.rs`, which passes at head, and AUTH-005 with test `works` in `tests/b.rs`, which is marked `#[ignore]`
- **THEN** the gate fails with `not-run AUTH-005 works` and reports no `not-run AUTH-004`
- **AND** the gate fails with `not-run AUTH-005 works` when that test is not ignored, but `Cargo.toml` declares the target `b` with `required-features = ["extra"]`, a feature that is off, so Cargo doesn't run it
- **AND** the gate fails with `not-run AUTH-005 works` when AUTH-005's `works` is in `tests/it/main.rs` under `#[cfg(any())]`, so it is compiled out, and `tests/it/child.rs`, a module of that target, has a test `works`, linked to no scenario, which passes
- **AND** the gate fails with `not-run AUTH-005 works` when AUTH-005's `works` is in `tests/b.rs` of `crates/b` under `#[cfg(any())]`, so it is compiled out, and `crates/a`, a workspace member that `specjutsu.toml` doesn't list, has a passing test `works` in `tests/a.rs`

#### Scenario: GATE-318 [keep] An integration test doesn't stand in for a same-named unit test
- **WHEN** a change adds AUTH-004 with test `works` in `mod tests` of `src/lib.rs`, which passes at head, and `tests/z.rs` has a test `works`, linked to no scenario, which fails at head
- **THEN** the gate reports no `failing AUTH-004` and no `not-run AUTH-004`
- **AND** the same holds when the package has no library and the linked `works` is in `mod tests` of `src/main.rs`

#### Scenario: GATE-319 [keep] A root test and an inline module's same-named test both count
- **WHEN** a change adds AUTH-004 with test `works` at the root of `tests/a.rs`, which passes at head, and AUTH-005 with test `works` in `mod m` of that file, which fails at head, and the tests run on one thread
- **THEN** the gate fails with `failing AUTH-005 works`
- **AND** when AUTH-005's `m::works` instead passes on base and at head, and AUTH-004's `works` fails its assertion on base, the gate fails with `green-on-base AUTH-005 works`

### Requirement: A file module's test is not the target file's
Within one test binary, on base, in the test-drift replay and at head, the gate SHALL NOT take
the result of a same-named test in a module that is a file of its own (`tests/sub.rs`,
`tests/sub/mod.rs`) for a test in a file that is its own test target (`tests/a.rs`), at its root
or in an inline module, when the binary printed a result of that name for the target file.

#### Scenario: GATE-320 A file module's same-named test doesn't stand in for the target file's
- **WHEN** a change adds AUTH-005 with test `works` in `tests/a.rs`, which fails at head, `tests/a.rs` has `mod sub;`, and `tests/sub/mod.rs` has a test `works`, linked to no scenario, which passes at head
- **THEN** the gate fails with `failing AUTH-005 works`
- **AND** when AUTH-005's `works` instead passes on base and at head, and `sub::works` fails its assertion on base and passes at head, the gate fails with `green-on-base AUTH-005 works`
- **AND** when AUTH-005's `works` instead fails its assertion on base and passes at head, and `sub::works` passes on base and at head, the gate passes and the ledger's `passed` record for AUTH-005 has the test `works`, not `sub::works`
- **AND** when AUTH-005's `works` is instead in `mod tests` of `tests/a.rs` and fails at head, and `sub::works` passes at head, the gate fails with `failing AUTH-005 works`
