## ADDED Requirements

### Requirement: sj test reports slow tests
After its summary line, `sj test` SHALL print one line `slow    <test> (<IDs>) <secs>s` for
each test that ran and took at least the slow threshold, slowest first, naming the test as
its `fail` line does, with the time in seconds to one decimal place. The ` (<IDs>)` part
SHALL be left out for a test with no IDs. A test with no reported time SHALL never be
listed. `sj test --json` SHALL give each test's time as `ms`, and leave it out when the
runner reports none.

#### Scenario: RUN-020 A test over the threshold is listed as slow
- **WHEN** the slow threshold is 5 seconds and a vitest run of `app/src/window.test.ts` reports `auto_007 holds the window` (AUTO-007) at 31.2 s, `auto_008 opens the window` (AUTO-008) at 6.0 s and `auto_009 closes it` at 0.4 s, all passing
- **THEN** after the summary `sj test` prints `slow    app/src/window.test.ts::auto_007 holds the window (AUTO-007) 31.2s`, then `slow    app/src/window.test.ts::auto_008 opens the window (AUTO-008) 6.0s`, and no line for `auto_009 closes it`

#### Scenario: RUN-021 JSON output carries each test's time
- **WHEN** `sj test --json` runs a vitest test reported at 0.250 s and a Cargo test
- **THEN** the vitest test's entry has `"ms": 250` and the Cargo test's entry has no `ms`

## MODIFIED Requirements

### Requirement: Output shows failures only
By default `sj test` SHALL print one summary line, then for each failing test only: its name, the scenario IDs it maps to, and a short excerpt of its failure output. Passing and ignored tests SHALL be counted in the summary but not listed, except for the `slow` lines of RUN-020.

#### Scenario: RUN-005 [keep] All passing prints a single line
- **WHEN** every test that ran passes and none is slow
- **THEN** the output is one summary line with the passed and ignored counts and no per-test lines

#### Scenario: RUN-006 A failing test is listed with its IDs and an excerpt
- **WHEN** test `gate_004_untested` (mapped to GATE-004) fails with a panic message
- **THEN** the output lists `gate_004_untested` with `GATE-004`
- **AND** shows an excerpt of its failure output that includes the panic message
- **AND** does not list any passing test

#### Scenario: RUN-007 Long failure output is truncated
- **WHEN** a failing test produces more failure output than the excerpt limit
- **THEN** the excerpt is cut at the limit and marked as truncated
