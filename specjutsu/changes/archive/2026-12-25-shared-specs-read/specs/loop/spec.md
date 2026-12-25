## ADDED Requirements

### Requirement: Tasks can name shared scenarios
A task of a local change SHALL be able to name an owned shared scenario, whether it is in the shared
`specs/` or in a shared open change. `sj test`, `sj next`,
`sj task done`, `sj spec check`, `sj spec show`, `sj verify` and the pre-edit hook SHALL treat it as
they treat a local one. A task that names a shared ID of a capability the repo doesn't own SHALL be
reported as unknown.

#### Scenario: LOOP-238 A shared scenario's test runs by ID
- **WHEN** `AUTH-001` is an owned shared scenario with a test, and `sj test AUTH-001` runs
- **THEN** it runs that test and records the result for `AUTH-001`

#### Scenario: LOOP-239 A task for a new shared scenario needs a red run
- **WHEN** in strict mode, one local task names the unchanged and tested shared `AUTH-001`, another the new `AUTH-002` whose test has never run, and `sj task done` runs for each
- **THEN** the first closes without a red run and the second is refused, naming `AUTH-002`

#### Scenario: LOOP-240 Next prints a shared scenario
- **WHEN** the next local task names the shared `AUTH-001`, and `sj next` runs
- **THEN** it prints `AUTH-001` with its WHEN and THEN lines

#### Scenario: LOOP-241 The hook holds source until a shared scenario is red
- **WHEN** the active local task names the new shared `AUTH-002`, which has no red run, and an agent edits a source file
- **THEN** the pre-edit hook blocks the edit and names `AUTH-002`

#### Scenario: LOOP-242 Check and verify accept an owned shared ID
- **WHEN** a local change's tasks name the owned shared `AUTH-001` in `specs/` and `AUTH-002` in a shared open change, and `sj spec check` and `sj verify` run
- **THEN** neither reports either ID as unknown

#### Scenario: LOOP-243 An unowned shared ID is unknown to a task
- **WHEN** a local change's task names `BILL-001`, whose capability the repo doesn't list, and `sj spec check` runs
- **THEN** it reports `unknown BILL-001`

#### Scenario: LOOP-244 Show prints a shared scenario
- **WHEN** `sj spec show AUTH-001` runs for an owned shared scenario
- **THEN** it prints its text and its file under `contract`

#### Scenario: LOOP-245 A finished shared scenario waits for the gate
- **WHEN** two local tasks name the new shared `AUTH-002` and `AUTH-004`, the first is closed, source has changed for the second, and `sj verify` runs
- **THEN** it lists `AUTH-002` as `awaiting-gate` and not as `unproven`
