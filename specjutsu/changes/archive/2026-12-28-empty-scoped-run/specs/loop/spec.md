## ADDED Requirements

### Requirement: sj verify reports a scenario whose tests didn't run
When a scenario's run in `sj verify` does not pass and has no failing test, no lost test and no build failure,
because it ran none of a suite's mapped tests, `sj verify` SHALL print the problem line
`not-run <ID>` with the fix `no linked test ran: un-skip it, check the runner's config or
run on a platform that builds it, then run sj test <ID>`, and SHALL NOT count older ledger records as proof of the scenario.

#### Scenario: LOOP-252 A test that stopped being built is not proven by its old runs
- **WHEN** an open change adds FOO-001, its test `foo_001_adds` has a red run and a passing run, the test then gets `#[cfg(any())]`, and `sj verify` runs
- **THEN** it prints a problem line `not-run FOO-001` with its fix line, does not print `verify: ok`, and exits 1

#### Scenario: LOOP-260 [keep] A lost test gets no not-run line
- **WHEN** an open change adds FOO-001, its only test `foo_001_aborts` calls `std::process::abort`, and `sj verify` runs
- **THEN** it prints a problem line `lost foo_001_aborts  FOO-001` and no `not-run` line
