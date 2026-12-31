## ADDED Requirements

### Requirement: A scenario of an open change that no task names fails the gate
For each change open in the spec root at head whose `tasks.md` holds at least one task,
`sj gate --base` SHALL report `uncovered <ID> (<change>)` for every scenario that
`sj spec check <change>` lists as uncovered, followed by the fix line
`fix: name <ID> in a task of <spec_root>/changes/<change>/tasks.md`. The report SHALL be a
failure, or a warning in mode `advisory` or with `[gate] uncovered = "warn"`. It SHALL cover a
change that was already open on the base branch, and a scenario copied unchanged into a
`## MODIFIED Requirements` block. Neither `legacy-tasks.txt` nor `trace-baseline.txt` SHALL excuse
it. A change with no task SHALL get no `uncovered` line.

#### Scenario: GATE-265 An unnamed scenario of a change already on main fails the gate
- **WHEN** `main` holds open change `add-login` under `specjutsu/changes/`, whose delta adds
  `AUTH-001` and `AUTH-002` and whose `tasks.md` holds only `- [ ] 1.1 Sign in (AUTH-001)`,
  `specjutsu.toml` has no `[gate]` table, branch `feature` changes only `README.md`, and
  `sj gate --base main` runs in mode `guided`
- **THEN** it exits 1 and prints `fail    uncovered AUTH-002 (add-login)` followed by
  `        fix: name AUTH-002 in a task of specjutsu/changes/add-login/tasks.md`, and no line
  contains `uncovered AUTH-001`
- **AND** after the task is changed to `- [ ] 1.1 Sign in (AUTH-001, AUTH-002)` and committed, the
  gate in mode `guided` prints no line containing `uncovered` and exits 0

#### Scenario: GATE-266 Advisory mode and the setting make uncovered a warning
- **WHEN** the branch of GATE-265 runs `sj gate --base main` once in mode `advisory`, and once in
  mode `guided` with `[gate] uncovered = "warn"` in `specjutsu.toml`
- **THEN** both runs exit 0 and print `warn    uncovered AUTH-002 (add-login)` followed by
  `        fix: name AUTH-002 in a task of specjutsu/changes/add-login/tasks.md`

#### Scenario: GATE-267 Only a change with a task is reported, and each change has its own line
- **WHEN** `main` holds the change `add-login` of GATE-265, open change `add-logout`, whose delta
  adds `AUTH-003`, with no `tasks.md`, open change `add-search`, whose delta adds `SEARCH-001`,
  with a `tasks.md` that holds no checkbox line, and open change `add-reset`, whose delta adds
  `AUTH-004` and whose `tasks.md` holds only `- [ ] 1.1 Reset (no-scenario: later)`, branch
  `feature` changes only `README.md`, and `sj gate --base main` runs in mode `guided`
- **THEN** it exits 1 and the only lines containing `uncovered` are
  `fail    uncovered AUTH-002 (add-login)` and `fail    uncovered AUTH-004 (add-reset)`, each
  followed by a fix line naming its own change's `tasks.md`

#### Scenario: GATE-270 Legacy tasks and a trace baseline don't excuse an uncovered scenario
- **WHEN** `main` holds open change `001-history`, whose delta adds `HISTORY-001`, whose
  `tasks.md` holds only `- [ ] T001 Ship it` and whose `legacy-tasks.txt` holds `T001 Ship it`,
  `sj trace --write-baseline` has been run and committed, branch `feature` changes only
  `README.md`, and `sj gate --base main` runs in mode `guided`
- **THEN** it exits 1 and prints `fail    uncovered HISTORY-001 (001-history)`

### Requirement: An unidentified scenario's failure says how to fix it
Under each `unidentified` failure `sj gate` SHALL print the fix line
`fix: give the scenario an ID in its heading; sj ids --write does it for this project's own specs`.

#### Scenario: GATE-268 An unidentified scenario is told how to get an ID
- **WHEN** a branch adds change `add-revocation` whose delta holds `#### Scenario: Revoked token`
  with no ID, and `sj gate --base main` runs
- **THEN** it exits 1 and prints a line starting `fail    unidentified Revoked token (` followed by
  `        fix: give the scenario an ID in its heading; sj ids --write does it for this project's own specs`
- **AND** after `sj ids --write` is run and committed, the gate prints no line containing
  `unidentified`

## MODIFIED Requirements

### Requirement: The gate reports a change the branch finished but did not archive
A change is finished when its `tasks.md` has at least one task and every task is checked. For each
change open at head that is finished there and was not already finished, under the same name, in an
open change folder of the merge base's own spec root, `sj gate --base <base>` SHALL report
`unarchived <change> (<n>/<n> tasks done)`, followed by the line
`        fix: once the final review approves, run sj spec archive <change>`. When `specjutsu.toml`
sets `spec_root = "openspec"` and `openspec/config.yaml` exists, the fix line SHALL instead be
`        fix: once the final review approves, run openspec archive <change> (or sj spec archive <change>)`.
It SHALL be a failure in
mode `guided` and `strict` and a warning in `advisory`. With `[gate] unarchived = "warn"` it SHALL be a
warning in every mode. Changes marked `Size: small` or `Kind: bug` SHALL be reported too.

#### Scenario: GATE-194 A finished change left open fails the gate
- **WHEN** branch `feature` adds change `add-login` with 2 of 2 tasks checked, every other rule
  passes, and `sj gate --base main` runs once in mode `guided` and once in mode `strict`
- **THEN** both runs exit 1 and print `fail    unarchived add-login (2/2 tasks done)` followed by
  `        fix: once the final review approves, run sj spec archive add-login`
- **AND** after `sj spec archive add-login` is run and committed, the gate prints no line
  containing `unarchived` and exits 0

#### Scenario: GATE-195 Advisory mode and the setting make it a warning
- **WHEN** the branch of GATE-194 runs `sj gate --base main` once in mode `advisory`, and once in
  mode `strict` with `[gate] unarchived = "warn"` in `specjutsu.toml`
- **THEN** both runs exit 0 and print `warn    unarchived add-login (2/2 tasks done)` followed by
  `        fix: once the final review approves, run sj spec archive add-login`

#### Scenario: GATE-196 Only the branch that finishes a change is told to archive it
- **WHEN** `main` holds open change `old-search` with 2 of 2 tasks checked and open change
  `add-login` with 1 of 2 checked, branch `feature` checks the last task of `add-login`, and
  `sj gate --base main` runs in mode `guided`
- **THEN** it exits 1 with `fail    unarchived add-login (2/2 tasks done)`, and no line names
  `old-search`

#### Scenario: GATE-197 A change with an open task or no tasks is not finished
- **WHEN** branch `feature` adds change `add-login` with 1 of 2 tasks checked, change `add-logout`
  with no `tasks.md`, and change `fix-rounding`, marked `Kind: bug`, with 1 of 1 checked, and
  `sj gate --base main` runs in mode `guided`
- **THEN** the only line containing `unarchived` is
  `fail    unarchived fix-rounding (1/1 tasks done)`

#### Scenario: GATE-269 The gate names openspec archive when the config names an OpenSpec folder
- **WHEN** `specjutsu.toml` holds `spec_root = "openspec"`, `openspec/config.yaml` exists, branch `feature` adds change
  `add-login` under `openspec/changes/` with 2 of 2 tasks checked, every other rule passes, and
  `sj gate --base main` runs in mode `guided`
- **THEN** it exits 1 and prints `fail    unarchived add-login (2/2 tasks done)` followed by
  `        fix: once the final review approves, run openspec archive add-login (or sj spec archive add-login)`
- **AND** with `openspec/config.yaml` deleted and committed, as `sj migrate --from openspec` leaves
  it, the fix line is `        fix: once the final review approves, run sj spec archive add-login`
