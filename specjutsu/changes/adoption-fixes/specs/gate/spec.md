## ADDED Requirements

### Requirement: A scenario of an open change that no task names fails the gate
For each change open in the spec root at head whose `tasks.md` holds at least one task,
`sj gate --base` SHALL report `uncovered <ID>` for every scenario that `sj spec check <change>`
lists as uncovered, followed by the fix line `fix: name <ID> in a task of <change>'s tasks.md`.
The report SHALL be a failure, or a warning in mode `advisory` or with
`[gate] uncovered = "warn"`. It SHALL cover a change that was already open on the base branch. A
change with no task SHALL get no `uncovered` line.

#### Scenario: GATE-265 An unnamed scenario of a change already on main fails the gate
- **WHEN** `main` holds open change `add-login`, whose delta adds `AUTH-001` and `AUTH-002` and
  whose `tasks.md` holds only `- [ ] 1.1 Sign in (AUTH-001)`, `specjutsu.toml` has no `[gate]`
  table, branch `feature` changes only `README.md`, and `sj gate --base main` runs once in mode
  `guided` and once in mode `strict`
- **THEN** both runs exit 1 and print `fail    uncovered AUTH-002` followed by
  `        fix: name AUTH-002 in a task of add-login's tasks.md`, and no line contains
  `uncovered AUTH-001`
- **AND** after the task is changed to `- [ ] 1.1 Sign in (AUTH-001, AUTH-002)` and committed, the
  gate prints no line containing `uncovered` and exits 0

#### Scenario: GATE-266 Advisory mode and the setting make uncovered a warning
- **WHEN** the branch of GATE-265 runs `sj gate --base main` once in mode `advisory`, and once in
  mode `strict` with `[gate] uncovered = "warn"` in `specjutsu.toml`
- **THEN** both runs exit 0 and print `warn    uncovered AUTH-002` followed by
  `        fix: name AUTH-002 in a task of add-login's tasks.md`

#### Scenario: GATE-267 A change with no task gets no uncovered line
- **WHEN** `main` holds open change `add-logout`, whose delta adds `AUTH-003`, with no `tasks.md`,
  and open change `add-search`, whose delta adds `SEARCH-001`, with a `tasks.md` that holds no
  checkbox line, branch `feature` changes only `README.md`, and `sj gate --base main` runs in mode
  `guided`
- **THEN** it exits 0 and prints no line containing `uncovered`

### Requirement: An unidentified scenario's failure says how to fix it
Under each `unidentified` failure for a scenario in the project's own spec root, `sj gate` SHALL
print the fix line `fix: run sj ids --write, then commit`. A scenario in shared specs SHALL get no
such line.

#### Scenario: GATE-268 An unidentified scenario is told to run sj ids
- **WHEN** a branch adds change `add-revocation` whose delta holds `#### Scenario: Revoked token`
  with no ID, and `sj gate --base main` runs
- **THEN** it exits 1 and prints a line starting `fail    unidentified Revoked token (` followed by
  `        fix: run sj ids --write, then commit`
- **AND** after `sj ids --write` is run and committed, the gate prints no line containing
  `unidentified`

### Requirement: In an OpenSpec folder the unarchived fix names OpenSpec's command first
When the spec root's folder is named `openspec`, the fix line under an `unarchived` line of
`sj gate` SHALL be
`fix: once the final review approves, run openspec archive <change> (or sj spec archive <change>)`.
With any other spec root the fix line SHALL stay as GATE-194 gives it.

#### Scenario: GATE-269 The gate names openspec archive in an OpenSpec folder
- **WHEN** `specjutsu.toml` has `spec_root = "openspec"`, branch `feature` adds change
  `add-login` under `openspec/changes/` with 2 of 2 tasks checked, every other rule passes, and
  `sj gate --base main` runs in mode `guided`
- **THEN** it exits 1 and prints `fail    unarchived add-login (2/2 tasks done)` followed by
  `        fix: once the final review approves, run openspec archive add-login (or sj spec archive add-login)`
