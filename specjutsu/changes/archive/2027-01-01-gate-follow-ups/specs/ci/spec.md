## MODIFIED Requirements

### Requirement: The gate renders a PR comment
`sj gate --format markdown` SHALL print a markdown comment body that begins with the line `<!-- specjutsu:gate -->`, then a summary line, then one table row per added, modified or implemented scenario with its ID, its evidence and its test. Each failure row SHALL carry a one-line fix hint. The hint of a `green-on-base` row SHALL be the text of the gate's `fix:` line for that failure (GATE-312). The body SHALL be at most 60,000 bytes. The exit code SHALL be the same as without `--format markdown`.

#### Scenario: CI-001 A passing gate renders a short comment
- **WHEN** a change adds AUTH-004 and AUTH-005, both red on base (`red:assert` and `red:compile`) and green on head, and `sj gate --base origin/main --format markdown` runs
- **THEN** the output starts with `<!-- specjutsu:gate -->`, its summary line contains `✅ gate: pass — 2 scenarios proven`, the table has two rows with `red:assert` and `red:compile`, and the exit code is 0

#### Scenario: CI-002 A failing gate lists each reason with a fix hint
- **WHEN** AUTH-004 has no test and AUTH-005's test passes on base
- **THEN** the summary line contains `❌ gate: fail`, the AUTH-004 row shows `untested` with the hint `add a test that names AUTH-004`, the AUTH-005 row shows `green-on-base` with the hint `the test passes on the base code: make it check the new behaviour, or mark AUTH-005 [keep] if its behaviour is unchanged`, and the exit code is 1

#### Scenario: CI-003 A very large result is truncated
- **WHEN** a change adds 2,000 scenarios and none has a test
- **THEN** the body is at most 60,000 bytes, failures are listed first, and the last line says how many rows were left out and to run `sj gate` locally for the full list
