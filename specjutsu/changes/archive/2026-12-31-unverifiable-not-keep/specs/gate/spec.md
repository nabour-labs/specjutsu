## ADDED Requirements

### Requirement: An accepted unverifiable test is not evidence
When an evidence test of a scenario is unverifiable on base and accepted, the gate SHALL NOT
report the scenario as `green:keep` or `green:linked`. A passing scenario with such a test and no
evidence test that is red on base SHALL NOT be listed in `proven`; the pass line SHALL count it
as unverifiable, and the PR comment SHALL show its evidence as `unverifiable` in the scenario
table, with no fix hint and not under `Kept behaviour`.

#### Scenario: GATE-271 A skipped suite's accepted keep test is not green:keep
- **WHEN** the merge base's Playwright suite has `red_on_base = "skip"` and `allow_unverifiable = true`, the change adds `[keep]` scenario CHAT-002 with its only test in that suite, the test passes at head, and `sj gate` runs
- **THEN** it prints `gate: pass — no scenario proven; 1 unverifiable` and the `warn    unverifiable CHAT-002 …` line, and `proven` in the JSON output doesn't list CHAT-002
- **AND** it prints the same pass line when CHAT-002 is not `[keep]`

#### Scenario: GATE-272 One unverifiable test is enough to lose green:keep
- **WHEN** `[keep]` scenario PAY-012 has one test that passes on base and at head and one unverifiable test that passes at head, and the gate runs with `--allow-unverifiable`
- **THEN** the gate passes, `proven` doesn't list PAY-012, its evidence is `unverifiable`, and the pass line is `gate: pass — no scenario proven; 1 unverifiable`

#### Scenario: GATE-273 An accepted unverifiable test is not green:linked
- **WHEN** an implemented scenario has one test that passes on base and at head and one accepted unverifiable test that passes at head
- **THEN** the gate passes, `proven` doesn't list it, and its evidence is `unverifiable`, not `green:linked`

#### Scenario: GATE-274 The PR comment doesn't list an unverifiable keep scenario as kept
- **WHEN** `sj gate --format markdown` reports `[keep]` scenario CHAT-002 whose only test is accepted as unverifiable
- **THEN** the scenario table has a CHAT-002 row with evidence `unverifiable` and an empty fix column, and there is no `Kept behaviour` heading
- **AND** the row reads the same, and never `green (exempt)`, when CHAT-002 is not `[keep]`

#### Scenario: GATE-275 [keep] A red test still proves a scenario with an unverifiable one
- **WHEN** a scenario has one test that fails an assertion on base and passes at head, and one accepted unverifiable test that passes at head
- **THEN** the gate passes it as `red:assert` with the pass line `gate: pass — 1 scenario proven (1 red:assert)`

#### Scenario: GATE-277 The pass line counts proven and unverifiable scenarios together
- **WHEN** one added scenario has a test that fails an assertion on base and passes at head, a different added scenario has only an accepted unverifiable test that passes at head, and the gate runs
- **THEN** the pass line is `gate: pass — 1 scenario proven (1 red:assert); 1 unverifiable`
