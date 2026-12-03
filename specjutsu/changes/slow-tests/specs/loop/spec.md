## ADDED Requirements

### Requirement: sj verify warns about slow scenarios
For each scenario `sj verify` checks, it SHALL print `warn    slow <ID> <test> <secs>s (over
<N>s)` for each of its tests whose latest ledger record has an `ms` of at least the slow
threshold, with the time to one decimal place. Its tests are the ones this run of `sj verify`
ran for that scenario; a test that no longer runs for it SHALL NOT be listed. A slow scenario SHALL NOT be a problem: with no
other problems `sj verify` SHALL still print `verify: ok` and exit 0. `sj verify --json` SHALL
list them under `slow`, each with its ID, test and `ms`.

#### Scenario: LOOP-060 Verify warns about a slow scenario and still passes
- **WHEN** change `autorun-window` adds AUTO-007, proven red-before-green, the slow threshold is 5 seconds, and the latest ledger record of its test `app/src/window.test.ts::auto_007 holds the window` has `ms` 31204
- **THEN** `sj verify autorun-window` prints `warn    slow AUTO-007 app/src/window.test.ts::auto_007 holds the window 31.2s (over 5s)` before `verify: ok` and exits 0

#### Scenario: LOOP-061 Only the latest record counts
- **WHEN** the same test's earlier record has `ms` 31204 and its latest record has `ms` 120
- **THEN** `sj verify autorun-window` prints no `slow` line for AUTO-007

#### Scenario: LOOP-062 A renamed slow test stops warning
- **WHEN** the latest record of `app/src/window.test.ts::auto_007 holds the window` has `ms` 31204, and the test is then renamed to `auto_007 keeps the window open` and runs in 0.12 s
- **THEN** `sj verify autorun-window` prints no `slow` line for AUTO-007
