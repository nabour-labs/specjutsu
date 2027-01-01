## MODIFIED Requirements

### Requirement: Each suite declares its red-on-base policy
A suite SHALL accept `red_on_base = "run"` (default), `red_on_base = "assert"`, or `red_on_base = "skip"` with a `reason`. In an `assert` suite, only an assertion failure on base SHALL count as red, and a target test that fails to compile or load on base SHALL fail the gate with `compile-red <ID> <test name> (suite requires an assertion failure on base)`. Target tests in a skipped suite SHALL be reported `unverifiable (<reason>)` and fail the gate unless it runs with `--allow-unverifiable` or the suite's `allow_unverifiable` is honoured. These rules hold for every runner, `cargo` included: a skipped suite's tests are not run on base. Head runs are never skipped.

#### Scenario: GATE-034 An e2e suite that skips red-on-base is unverifiable
- **WHEN** the Playwright suite declares `red_on_base = "skip"`, `reason = "needs staging API"`, and CHAT-002's only test is in it
- **THEN** the gate fails with `unverifiable CHAT-002 sends a message (needs staging API)`
- **AND** with `--allow-unverifiable` it passes with that line as a warning, provided the test passes at head

#### Scenario: GATE-061 [keep] An assert suite rejects a compile red
- **WHEN** the vitest suite of `apps/api` declares `red_on_base = "assert"`, AUTH-004's test fails to load on base, and passes at head
- **THEN** the gate fails with reason `compile-red AUTH-004 <test name> (suite requires an assertion failure on base)`

#### Scenario: GATE-276 A cargo suite that skips red-on-base is unverifiable
- **WHEN** a `cargo` suite declares `red_on_base = "skip"`, `reason = "needs staging"`, and MATH-001's only test `math_001_adds` is in it
- **THEN** `sj gate` doesn't run the test on base and fails with `unverifiable MATH-001 math_001_adds (needs staging)`
- **AND** with `--allow-unverifiable` it passes with that line as a warning, provided the test passes at head
- **AND** MATH-002, tested in another package's `cargo` suite without `skip`, still runs on base and is proven `red:assert`
