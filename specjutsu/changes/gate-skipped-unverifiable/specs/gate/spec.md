## ADDED Requirements

### Requirement: Each test has its own base result
The gate SHALL judge each target test by its own base result, test-drift replay and untouched
status, even when another test of the same
scenario, in another file, has the same name. A same-named test in a running suite SHALL NOT stop
a skipped suite's test being accepted. A name shared by several skipped suites is still a warning
only when every one of them accepts (GATE-258).

#### Scenario: GATE-304 A running suite's result doesn't replace a skipped test's
- **WHEN** the Vitest suite of `apps/api` runs on base, the Playwright suite of `apps/app` has `red_on_base = "skip"`, `reason = "needs staging API"` and no `allow_unverifiable`, the change adds CHAT-002 with a test `sends a message` in each, both pass at head, and the Vitest one fails its assertion on base
- **THEN** the gate fails with `unverifiable CHAT-002 sends a message (needs staging API)`
- **AND** when the Vitest test passes on base instead, the gate fails with one `green-on-base CHAT-002 sends a message` line and that `unverifiable` line
- **AND** when the Vitest test fails on base and the merge base's Playwright suite accepts, the gate passes, that line is a warning and CHAT-002 is proven `red:assert`

#### Scenario: GATE-305 [keep] Same-named tests that all fail on base prove the scenario
- **WHEN** two Vitest suites, `apps/api` listed first and `apps/app`, each have a CHAT-002 test `sends a message`, and both fail their assertion on base and pass at head
- **THEN** the gate passes and CHAT-002 is proven `red:assert`

#### Scenario: GATE-306 A same-named passing test doesn't hide a weakened one
- **WHEN** two Vitest suites, `apps/api` listed first and `apps/app`, each have a CHAT-002 test `sends a message`, both committed as `test(CHAT-002): red`, the `apps/api` one is then weakened so that it passes at head while its committed version fails on head's code, and the `apps/app` one is unedited and passes on head's code
- **THEN** the gate fails with one `test-weakened CHAT-002 sends a message` line

#### Scenario: GATE-307 A new test isn't untouched because a same-named one is
- **WHEN** the change rewords AUTH-005, whose unedited test `refreshes` in `apps/api` passes on base, adds `rejects expired`, which fails on base and passes at head, and adds another test `refreshes` with a different body in `apps/app`, which passes on base
- **THEN** the gate fails with one `green-on-base AUTH-005 refreshes` line, and still reports the `apps/api` test as `untouched`
- **AND** when the only red test is instead the new `refreshes` in `apps/app`, with no `rejects expired`, the gate passes AUTH-005 `red:assert` and reports the `apps/api` test as `untouched`

#### Scenario: GATE-308 A running suite's green result isn't replaced by another's red one
- **WHEN** two Vitest suites, `apps/api` listed first and `apps/app`, each have a CHAT-002 test `sends a message`, the `apps/api` one passes on base and the `apps/app` one fails its assertion on base
- **THEN** the gate fails with one `green-on-base CHAT-002 sends a message` line

#### Scenario: GATE-309 A running cargo test doesn't replace a skipped one's line
- **WHEN** two `cargo` packages each have a MATH-001 test `math_001_adds`, one package's suite has `red_on_base = "skip"` with `reason = "needs staging"`, and the other's test fails its assertion on base, and both pass at head
- **THEN** the gate fails with `unverifiable MATH-001 math_001_adds (needs staging)`
