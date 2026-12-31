## MODIFIED Requirements

### Requirement: Import is a dry run unless asked to write
`sj import speckit` SHALL print, per feature, the counts of requirements, scenarios and gaps, and SHALL write nothing. With `--write` it SHALL perform the conversion. A feature that is already imported SHALL be skipped, SHALL NOT count in the summary, and SHALL be reported as `skipped <name> (already imported)`, or as `skipped <name> (already imported; its spec.md changed since)` when the feature's `spec.md` is not byte-identical to the `speckit-spec.txt` of its converted change, open or archived, or there is no such copy. A feature is already imported when `<spec_root>/specs/<name>/spec.md`, the folder `<spec_root>/changes/<name>/` or a folder `<spec_root>/changes/archive/<date>-<name>/` exists. When `<spec_root>/principles.md` exists it SHALL be left as it is. With `--force` nothing SHALL be skipped: an imported feature is converted again and `principles.md` is overwritten. The import SHALL NOT refuse because an earlier import's files exist. With `--baseline`, the refusal of 'A baseline is not written over a re-import' comes first: the import exits 2 instead of skipping. `--json` SHALL list only the features that are not skipped. With or without `--write`, its output SHALL end with a summary of the features, requirements and scenarios, the unrecognised `FR-`/`AC-` lines and the IDs defined more than once, followed only by the hint line of a written import that leaves an open change.

#### Scenario: IMP-001 Dry run writes nothing
- **WHEN** `sj import speckit` runs in a repository with `specs/001-chrome-ai-agent/` (6 requirements, 5 scenarios) and `specs/002-history/` (2 requirements, 1 scenario)
- **THEN** it prints the counts for `001-chrome-ai-agent`, and `git status` shows no change
- **AND** the output ends with `summary: 2 features, 8 requirements, 6 scenarios`, `unrecognised FR/AC lines: 0` and `IDs defined more than once: 0`

#### Scenario: IMP-040 A second import adds only the new feature
- **WHEN** `sj import speckit --write` has converted an unfinished `specs/001-token-expiry/` (2 scenarios, `TOKENEXPIRY-001` and `TOKENEXPIRY-002`) with `.specify/memory/constitution.md` into `specjutsu/`, the converted `tasks.md` and `principles.md` are then edited, all is committed, `specs/002-refresh/` (unfinished, 1 scenario) is added, and `sj import speckit --write` runs again
- **THEN** it exits 0 and prints `skipped 001-token-expiry (already imported)`, `import: wrote 1 feature` and a line starting `summary: 1 feature,`
- **AND** `specjutsu/changes/002-refresh/specs/002-refresh/spec.md` holds `REFRESH-001`, and `git status` shows no modified file under `specjutsu/changes/001-token-expiry/` and `specjutsu/principles.md` unmodified
- **AND** no line of the output contains `already exist`

#### Scenario: IMP-041 An import with nothing new writes nothing and succeeds
- **WHEN** the import of `specs/001-token-expiry/` is committed, and then `sj import speckit --write` and `sj import speckit` with no flag each run
- **THEN** each exits 0 and prints `skipped 001-token-expiry (already imported)`; the first prints `import: wrote 0 features`, the second `import: 0 features (dry run; --write converts them)`, and `git status` shows no change

#### Scenario: IMP-042 A feature archived since its import is still skipped
- **WHEN** the tasks of the imported `001-token-expiry` have been ticked and it has been archived with `sj spec archive`, so only `specjutsu/specs/001-token-expiry/spec.md` and a folder under `specjutsu/changes/archive/` remain, all is committed, and `sj import speckit --write` runs
- **THEN** it exits 0, prints `skipped 001-token-expiry (already imported)`, and `git status` shows no change

#### Scenario: IMP-051 A skipped feature whose source changed is named as such
- **WHEN** `specs/001-token-expiry/spec.md` gains an acceptance item after its import, and `sj import speckit` runs with no flag
- **THEN** it prints `skipped 001-token-expiry (already imported; its spec.md changed since)` and exits 0

## ADDED Requirements

### Requirement: A forced import keeps the ID of a scenario whose steps are the same
With `--force`, a scenario of an already imported feature SHALL keep the ID of the scenario in that feature's converted spec whose GIVEN, WHEN and THEN lines are the same. The converted spec is the open change's delta when the change folder exists, and `<spec_root>/specs/<name>/spec.md` otherwise. Scenarios with the same steps SHALL be matched in file order, and each ID SHALL be used once. A scenario with no such match SHALL get the next free ID, and an ID with no match SHALL NOT be given to another scenario.

#### Scenario: IMP-043 Importing again with --force keeps the IDs when an item is inserted
- **WHEN** `specs/001-token-expiry/` was imported as an open change with `TOKENEXPIRY-001` (when `it is checked at 200`) and `TOKENEXPIRY-002` (when `it is checked at 100`), a new acceptance item, when `it is checked at 150`, is then inserted between the two in `specs/001-token-expiry/spec.md`, and `sj import speckit --write --force` runs
- **THEN** in the converted spec the scenario with `it is checked at 200` is `TOKENEXPIRY-001`, the one with `it is checked at 100` is `TOKENEXPIRY-002`, the one with `it is checked at 150` is `TOKENEXPIRY-003`, and there is no other scenario ID

### Requirement: A written import says what an open change still needs
When `sj import speckit --write` converts at least one unfinished feature, the last line of its output SHALL be `hint    in each open change, name every scenario's ID in a task of tasks.md, and give each gap a scenario or delete its requirement; sj verify lists what is left`. A dry run, a write that converts only finished features, and `--json` SHALL NOT print it.

#### Scenario: IMP-044 The hint follows a write that leaves an open change
- **WHEN** `sj import speckit --write` converts an unfinished `specs/002-history/` and a finished `specs/001-chrome-ai-agent/`
- **THEN** the last line of its output is `hint    in each open change, name every scenario's ID in a task of tasks.md, and give each gap a scenario or delete its requirement; sj verify lists what is left`
- **AND** `sj import speckit` with no flag, and `sj import speckit --write` on the finished feature alone, print no line starting `hint    in each open change`
