## ADDED Requirements

### Requirement: sj verify checks the changes the branch archived
`sj verify` SHALL check each scenario of a change the branch archived that the gate classifies as
added or modified, as it checks the scenarios of an open change: it runs the scenario's tests and
reports `untested`, a failing test and `unproven`, with the same `fix:` lines. A change is archived
by the branch when its folder under `changes/archive/` is not on the merge base. Its scenarios are
the scenarios in `specs/` at head that have the ID of a scenario of its delta, or the name and
steps of one, ignoring the ID and a `[keep]` marker, so one that got its ID only after the archive
is checked too. A scenario of such a change that the gate classifies otherwise SHALL NOT be
checked. A scenario of such a change SHALL count as kept when the gate counts it as kept
(GATE-079), though `sj spec archive` removes the `[keep]` marker from `specs/`: it then needs a
passing run and no red run.

`sj verify <change>` SHALL accept the name of a change the branch archived and check only that
change's scenarios. A name that is neither an open change nor a change the branch archived SHALL
stay the error `no open change`, with exit 2.

#### Scenario: LOOP-278 Verify reports an untested scenario of a change the branch archived
- **WHEN** `main` holds the open change `add-math`, which adds MATH-001 with an unchecked task
  naming it and no test; the branch checks the task and archives `add-math`
- **THEN** `sj verify` prints `untested MATH-001` and exits 1

#### Scenario: LOOP-279 Verify asks for the red run of an archived change's scenario
- **WHEN** `main` holds the open change `add-math`, which adds MATH-001; the branch adds the code
  and then a test of MATH-001, so the ledger has only passing runs, checks a task naming MATH-001
  and archives `add-math` with `--force`
- **THEN** `sj verify` prints `unproven MATH-001 (no red run recorded)`, then
  `        fix: run sj gate --base main to prove it on the base code, or mark it [keep] if its behaviour is unchanged`,
  and exits 1

#### Scenario: LOOP-280 [keep] Verify passes after archiving a change finished on the merge base
- **WHEN** in guided mode `main` holds the open change `add-math`, which adds MATH-001 with its
  only task checked and no test; the branch archives `add-math` with `--force`
- **THEN** `sj verify` prints `verify: ok` and exits 0

#### Scenario: LOOP-281 Verify accepts the name of a change the branch archived
- **WHEN** the branch of LOOP-278 runs `sj verify add-math`
- **THEN** it prints `untested MATH-001` and exits 1

#### Scenario: LOOP-282 [keep] A change archived on the merge base is not a change to verify
- **WHEN** `main` archived `add-math`, and a branch runs `sj verify add-math`
- **THEN** it exits 2 with an error containing ``no open change `add-math` ``

#### Scenario: LOOP-283 [keep] A kept scenario of an archived change needs no red run
- **WHEN** `main` holds the open change `add-math`, which adds `MATH-001 [keep]` with an unchecked
  task naming it; the branch adds a test of MATH-001 that passes on `main`, so the ledger has only
  passing runs, checks the task and archives `add-math`
- **THEN** `sj verify` prints `verify: ok` and exits 0

#### Scenario: LOOP-284 Verify checks a change the branch created and archived
- **WHEN** `main` has no open change; the branch creates the change `add-math`, which adds
  MATH-001 with a checked task naming it and no test, and archives it with `--force`
- **THEN** `sj verify` prints `untested MATH-001` and exits 1

#### Scenario: LOOP-285 Verify checks a scenario given its ID after the archive
- **WHEN** `main` holds the open change `add-math`, which adds the scenario `Adds two numbers`
  with no ID and no test; the branch checks its task, archives `add-math` with `--force`, then
  runs `sj ids --write`, which writes MATH-001 to `specs/` only
- **THEN** `sj verify` prints `untested MATH-001` and exits 1
