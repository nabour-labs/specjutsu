## MODIFIED Requirements

### Requirement: Output shows failures only
By default `sj test` SHALL print one summary line, then for each failing test only: its name, the scenario IDs it maps to, and a short excerpt of its failure output. The excerpt SHALL always include the lines that state the failure (panic, assertion or error message with its expected and actual values), even when they fall after the excerpt limit. `sj test --verbose` SHALL print the whole failure output of each failing test instead of an excerpt. Passing and ignored tests SHALL be counted in the summary but not listed, except for the `slow` lines of RUN-020.

#### Scenario: RUN-005 [keep] All passing prints a single line
- **WHEN** every test that ran passes and none is slow
- **THEN** the output is one summary line with the passed and ignored counts and no per-test lines

#### Scenario: RUN-006 [keep] A failing test is listed with its IDs and an excerpt
- **WHEN** test `gate_004_untested` (mapped to GATE-004) fails with a panic message
- **THEN** the output lists `gate_004_untested` with `GATE-004`
- **AND** shows an excerpt of its failure output that includes the panic message
- **AND** does not list any passing test

#### Scenario: RUN-007 [keep] Long failure output is truncated
- **WHEN** a failing test produces more failure output than the excerpt limit
- **THEN** the excerpt is cut at the limit and marked as truncated

#### Scenario: RUN-022 A failure message past the limit is still shown
- **WHEN** a failing test prints 25 lines of output and its panic message `assertion failed: left == right` is line 24
- **THEN** the excerpt includes that panic message line, and the truncation marker counts only the lines left out

#### Scenario: RUN-023 Verbose prints the whole failure output
- **WHEN** `sj test --verbose` runs a failing test that prints 25 lines of output
- **THEN** all 25 lines are printed and no truncation marker appears
