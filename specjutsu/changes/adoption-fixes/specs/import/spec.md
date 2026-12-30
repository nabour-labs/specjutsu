## MODIFIED Requirements

### Requirement: Import is a dry run unless asked to write
`sj import speckit` SHALL print, per feature, the counts of requirements, scenarios and gaps, and SHALL write nothing. With `--write` it SHALL perform the conversion. A feature that is already imported SHALL be skipped and reported as `skipped <name> (already imported)`, and SHALL NOT count in the summary. A feature is already imported when `<spec_root>/specs/<name>/spec.md`, the folder `<spec_root>/changes/<name>/` or a folder `<spec_root>/changes/archive/<date>-<name>/` exists. When `<spec_root>/principles.md` exists it SHALL be left as it is. With `--force` nothing SHALL be skipped: an imported feature is converted again and `principles.md` is overwritten. The import SHALL NOT refuse because an earlier import's files exist. With or without `--write`, its output SHALL end with a summary of the features, requirements and scenarios, the unrecognised `FR-`/`AC-` lines and the IDs defined more than once.

#### Scenario: IMP-001 Dry run writes nothing
- **WHEN** `sj import speckit` runs in a repository with `specs/001-chrome-ai-agent/` (6 requirements, 5 scenarios) and `specs/002-history/` (2 requirements, 1 scenario)
- **THEN** it prints the counts for `001-chrome-ai-agent`, and `git status` shows no change
- **AND** the output ends with `summary: 2 features, 8 requirements, 6 scenarios`, `unrecognised FR/AC lines: 0` and `IDs defined more than once: 0`

#### Scenario: IMP-040 A second import adds only the new feature
- **WHEN** `sj import speckit --write` has converted an unfinished `specs/001-token-expiry/` (2 scenarios, `TOKENEXPIRY-001` and `TOKENEXPIRY-002`) with `.specify/memory/constitution.md`, the converted `tasks.md` and `principles.md` are then edited and committed, `specs/002-refresh/` (unfinished, 1 scenario) is added, and `sj import speckit --write` runs again
- **THEN** it exits 0, prints `skipped 001-token-expiry (already imported)` and `import: wrote 1 feature`, and its output ends with a summary starting `summary: 1 feature,`
- **AND** `<spec_root>/changes/002-refresh/specs/002-refresh/spec.md` holds `REFRESH-001`, and `git status` shows no modified file under `<spec_root>/changes/001-token-expiry/` and `principles.md` unmodified
- **AND** no line of the output contains `already exist`

#### Scenario: IMP-041 An import with nothing new writes nothing and succeeds
- **WHEN** `sj import speckit --write` runs a second time with no new feature, and `sj import speckit` runs with no flag
- **THEN** each exits 0 and prints `skipped 001-token-expiry (already imported)`; the first prints `import: wrote 0 features`, the second `import: 0 features (dry run; --write converts them)`, and `git status` shows no change

#### Scenario: IMP-042 A feature archived since its import is still skipped
- **WHEN** the imported `001-token-expiry` of IMP-040 has been archived with `sj spec archive`, so only `<spec_root>/specs/001-token-expiry/spec.md` and a folder under `<spec_root>/changes/archive/` remain, and `sj import speckit --write` runs
- **THEN** it exits 0, prints `skipped 001-token-expiry (already imported)`, and `git status` shows no change

## ADDED Requirements

### Requirement: A forced import keeps the scenario IDs it gave before
With `--force`, a scenario of an already imported feature SHALL keep the ID of the scenario in that feature's converted spec whose name starts with the same `US<N>.<M>`. A scenario with no such match SHALL get the next free ID.

#### Scenario: IMP-043 Importing again with --force keeps the IDs
- **WHEN** `specs/001-token-expiry/` was imported with `TOKENEXPIRY-001 US1.1 …` and `TOKENEXPIRY-002 US1.2 …`, a third acceptance item is then added to User Story 1 in `specs/001-token-expiry/spec.md`, and `sj import speckit --write --force` runs
- **THEN** the converted spec holds `TOKENEXPIRY-001 US1.1`, `TOKENEXPIRY-002 US1.2` and `TOKENEXPIRY-003 US1.3`, and no other scenario ID

### Requirement: A written import says what an open change still needs
When `sj import speckit --write` converts at least one unfinished feature, the last line of its output SHALL be `hint    in each open change, name every scenario's ID in a task of tasks.md, and give each gap a scenario or delete its requirement; sj verify lists what is left`. A dry run, or a write that converts only finished features, SHALL NOT print it.

#### Scenario: IMP-044 The hint follows a write that leaves an open change
- **WHEN** `sj import speckit --write` converts an unfinished `specs/002-history/` and a finished `specs/001-chrome-ai-agent/`
- **THEN** the last line of its output is `hint    in each open change, name every scenario's ID in a task of tasks.md, and give each gap a scenario or delete its requirement; sj verify lists what is left`
- **AND** `sj import speckit` with no flag, and `sj import speckit --write` on the finished feature alone, print no line starting `hint    in each open change`
