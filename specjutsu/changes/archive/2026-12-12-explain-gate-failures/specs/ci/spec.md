## ADDED Requirements

### Requirement: A failed gate explains itself in the Actions log
`sj gate` and `sj audit` SHALL accept `--annotations <file>` and write to it one GitHub
workflow command `::error title=specjutsu <command>::<failure>` per failure, with its fix hint
on a second line encoded as `%0A`, and nothing when they pass. The markdown comment SHALL show
each problem's fix hint under "Other problems". The action SHALL print the result and the
annotations to the step log.

#### Scenario: CI-015 The gate writes one error annotation per failure
- **WHEN** the change edits `src/auth.rs` with no scenario and no exemption, and `sj gate --base main --annotations notes.txt` runs
- **THEN** `notes.txt` has exactly one line, starting `::error title=specjutsu gate::unspecified change: src/auth.rs%0Afix: ` and containing `Specjutsu-Exempt`

#### Scenario: CI-016 The audit writes one error annotation per failure
- **WHEN** the change adds `it.only("checkout")` and `sj audit --base main --annotations notes.txt` runs
- **THEN** `notes.txt` has one line starting `::error title=specjutsu audit::` that contains `focused-test` and `remove .only`

#### Scenario: CI-017 The action prints the result and the errors to the step log
- **WHEN** the action's gate fails with the annotation `::error title=specjutsu gate::unspecified change: src/a.rs`
- **THEN** the step's stdout contains the gate's markdown result and that `::error` line, and the step fails

#### Scenario: CI-018 Other problems in the comment show their fix
- **WHEN** the change edits `src/auth.rs` with no scenario and no exemption, and `sj gate --base main --format markdown` runs
- **THEN** under **Other problems** the line for `unspecified change: src/auth.rs` is followed by its fix containing `Specjutsu-Exempt`
