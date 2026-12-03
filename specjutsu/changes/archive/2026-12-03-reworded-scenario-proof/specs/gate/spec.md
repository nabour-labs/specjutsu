## MODIFIED Requirements

### Requirement: New tests fail on the base code (red-on-base)
For each added or modified scenario, the gate SHALL check out the base commit,
overlay only the change's added and modified test files, and run that
scenario's tests. Each test MUST fail there, except as below. A test that does not compile or is
not found on base counts as failed and is recorded as `red:compile`; an
assertion failure is recorded as `red:assert`.

A test is **untouched** when base has a test linked to the same scenario with the same text,
including the attributes and decorators directly above it, and ignoring whitespace, comments
above it and the test's own name. For a **modified** scenario, the gate SHALL
accept an untouched test that passes on base when at least one other test of the scenario, not
untouched, is red there. It SHALL list each accepted test as
`info    green-on-base <ID> <test> (untouched; <ID> is proven by <red test>)`.

#### Scenario: GATE-007 A new test that already passes on base fails the gate
- **WHEN** the test for AUTH-004 passes when run against the base code
- **THEN** the gate fails with reason `green-on-base AUTH-004 <test name>`

#### Scenario: GATE-008 Assertion failure on base is accepted as red
- **WHEN** the test for AUTH-004 compiles on base and fails an assertion, then passes on head
- **THEN** that scenario passes red-on-base, recorded as `red:assert`

#### Scenario: GATE-009 Compile failure on base is accepted as red, recorded distinctly
- **WHEN** the test for AUTH-004 calls a function that does not exist on base, so it fails to compile there
- **THEN** that scenario passes red-on-base, recorded as `red:compile`

#### Scenario: GATE-010 Only the change's test files are overlaid on base
- **WHEN** the change edits `src/auth.rs` and adds `tests/auth.rs`
- **THEN** the base run uses base's `src/auth.rs` and the head's `tests/auth.rs`, and the working tree of the head checkout is left untouched

#### Scenario: GATE-011 Tests inline in implementation files are reported as unverifiable
- **WHEN** the only test for AUTH-004 lives in a `#[cfg(test)]` module inside `src/auth.rs`
- **THEN** red-on-base for AUTH-004 is reported as `unverifiable` with a hint to move the test to `tests/`, and the gate fails unless run with `--allow-unverifiable`

#### Scenario: GATE-081 An untouched green test of a modified scenario is accepted beside a red one
- **WHEN** the change rewords modified scenario AUTH-005, adds the test `auth_005_rejects_expired`, which fails its assertion on base and passes at head, and leaves the existing test `auth_005_refreshes` unedited, which passes on base and at head
- **THEN** the gate passes AUTH-005 with evidence `red:assert` and prints `info    green-on-base AUTH-005 auth_005_refreshes (untouched; AUTH-005 is proven by auth_005_rejects_expired)`

#### Scenario: GATE-082 A renamed test with the same body is untouched
- **WHEN** the change of GATE-081 also renames `auth_005_refreshes` to `auth_005_refreshes_valid_tokens` without changing its body
- **THEN** the gate passes AUTH-005 with evidence `red:assert`

#### Scenario: GATE-083 [keep] An edited test that passes on base still fails the gate
- **WHEN** the change of GATE-081 also adds an assertion to `auth_005_refreshes`, and that test still passes on base
- **THEN** the gate fails with reason `green-on-base AUTH-005 auth_005_refreshes`

#### Scenario: GATE-084 [keep] A modified scenario whose tests all pass on base still fails the gate
- **WHEN** the change rewords AUTH-005 without `[keep]` and its two untouched tests pass on base and at head
- **THEN** the gate fails with one `green-on-base AUTH-005` reason per test

#### Scenario: GATE-085 [keep] An untouched test that is red on base does not excuse another
- **WHEN** the change rewords AUTH-005 and leaves both its tests unedited, and on base one passes and the other fails to compile because the change added another test to its file
- **THEN** the gate fails with reason `green-on-base AUTH-005` naming the test that passes

#### Scenario: GATE-086 [keep] An added scenario still needs every test red
- **WHEN** the change adds AUTH-006 with one test that fails on base and one that passes on base
- **THEN** the gate fails with reason `green-on-base AUTH-006` naming the test that passes

#### Scenario: GATE-087 [keep] A test newly linked to a modified scenario is not untouched
- **WHEN** the change rewords AUTH-005, adds a test for it that is red on base, and links the existing test `refreshes_tokens`, which base links to AUTH-001 only, to AUTH-005, where it passes on base
- **THEN** the gate fails with reason `green-on-base AUTH-005 refreshes_tokens`

#### Scenario: GATE-088 [keep] Changed parameters above a test are an edit
- **WHEN** the change of GATE-081 also changes the `@pytest.mark.parametrize` values above the pytest test `test_auth_005_refreshes`, whose body stays the same and which still passes on base
- **THEN** the gate fails with reason `green-on-base AUTH-005 test_auth_005_refreshes`
