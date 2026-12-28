## ADDED Requirements

### Requirement: A failing linked test keeps a scenario red
`sj status` and `sj task done` SHALL judge a scenario by its latest result across all its
tests, so one failing test keeps it red and unproven.

#### Scenario: LOOP-247 Status counts a scenario with one failing test as red
- **WHEN** an open change adds AUTH-001, its ledger holds a `failed` record on tree A, and then one run on tree B records a `failed` and a `passed` record for it from two tests, in that order
- **THEN** `sj status` counts AUTH-001 as red, not proven

#### Scenario: LOOP-248 Strict task done refuses a scenario with one failing test
- **WHEN** mode is `strict`, the ledger is as in LOOP-247, and task 1.1 names AUTH-001
- **THEN** `sj task done <change> 1.1` exits 1, names AUTH-001 with `latest failed`, and leaves the box unchecked

## MODIFIED Requirements

### Requirement: sj verify reuses a passing run of an unchanged tree
Before it runs a scenario's tests, `sj verify` SHALL look up the scenario's latest ledger run: the
run of the scenario's most recent record. It SHALL reuse that run, and not run the tests again,
when all of these hold: the run's tree hash equals the work tree's hash now, or the two trees
differ only in Markdown files under the spec root; every test now linked to the scenario has a
record in that run; and every record of the scenario in that run passed, so a failed, skipped or
build-failed one blocks reuse; and the scenario's latest result, as `sj ledger` reports it, is
`passed`, so a failing test that run did not run blocks reuse too. A reused scenario
SHALL count as passing, and `sj verify` SHALL record no new run for it. `sj verify` SHALL print
one line `info    cached <IDs> (same tree as their last passing run; --fresh re-runs them)`
before the `verify:` line, with the reused IDs comma-separated in the order verify checked them,
and `sj verify --json` SHALL list them under `cached`. With `--fresh`, `sj verify` SHALL run
every scenario's tests and reuse none.

#### Scenario: LOOP-122 Verify reuses a passing run on the same tree
- **WHEN** change `autorun-window` adds AUTO-007, proven red-before-green, and its last `sj verify autorun-window` run passed with no file changed since
- **THEN** a second `sj verify autorun-window` prints `info    cached AUTO-007 (same tree as their last passing run; --fresh re-runs them)` and `verify: ok`, exits 0, and the ledger has no new record

#### Scenario: LOOP-123 A changed file runs the scenario again
- **WHEN** AUTO-007's last run passed and a file in the work tree changed after it
- **THEN** `sj verify autorun-window` runs AUTO-007's test, appends a record for it with the new tree hash, and prints no `cached` line

#### Scenario: LOOP-124 A failing run is never reused
- **WHEN** AUTO-007's latest run, on the current work tree, failed
- **THEN** `sj verify autorun-window` runs AUTO-007's test again and appends a record for it

#### Scenario: LOOP-125 A run that missed a linked test is not reused
- **WHEN** AUTO-007 is linked to two tests, and its latest record comes from a run of AUTO-008 on the current work tree that ran only the one test the two scenarios share
- **THEN** `sj verify autorun-window` runs AUTO-007's tests and prints no `cached` line

#### Scenario: LOOP-130 Spec and task edits keep a cached run
- **WHEN** AUTO-007's last run passed, and since then only `openspec/changes/autorun-window/tasks.md` changed (a task's checkbox was ticked)
- **THEN** `sj verify autorun-window` prints `info    cached AUTO-007 (same tree as their last passing run; --fresh re-runs them)` and the ledger has no new record

#### Scenario: LOOP-126 --fresh runs every scenario
- **WHEN** AUTO-007's last run passed on the current work tree
- **THEN** `sj verify autorun-window --fresh` runs AUTO-007's test, appends a record for it, and prints no `cached` line, and `sj verify autorun-window --json` lists `"cached": ["AUTO-007"]` before that

#### Scenario: LOOP-249 A scenario the ledger holds red is run again
- **WHEN** AUTO-007's ledger holds a `failed` record from a test it no longer has, then a run on the current work tree with `"whole": []` in which every linked test passed
- **THEN** `sj verify autorun-window` runs AUTO-007's tests and prints no `cached` line, and `sj ledger AUTO-007` then reports latest passed
