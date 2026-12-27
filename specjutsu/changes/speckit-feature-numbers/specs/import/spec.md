## ADDED Requirements

### Requirement: A feature keeps its number
`sj import speckit` and `sj migrate --from speckit` SHALL name each feature by its folder name, number included: its capability folder, its change folder and its `name` in `--json`. The `[ids.prefixes]` entry for an imported feature SHALL be keyed by that name. The number SHALL NOT be part of a derived ID prefix.

#### Scenario: IMP-028 A feature is found by its numbered name
- **WHEN** `sj import speckit --write` runs on an unfinished `specs/193-some-feature/` and a finished `specs/002-history/`
- **THEN** `sj spec show 193-some-feature` prints `change 193-some-feature` and `sj spec show 002-history` prints `change 002-history`
- **AND** the first scenario of `193-some-feature` is `SOMEFEATURE-001`
- **AND** `sj import speckit --json` gives the feature `"name": "193-some-feature"`
- **AND** a `specs/20260101-120000-export/` imported with them is named `20260101-120000-export`

#### Scenario: IMP-029 A prefix is configured under the numbered name
- **WHEN** `specjutsu.toml` holds `[ids.prefixes]` with `193-some-feature = "SF"` and `some-feature = "OLD"`, and `sj import speckit --write` runs on `specs/193-some-feature/`
- **THEN** its first scenario is `SF-001`

## MODIFIED Requirements

### Requirement: Import is a dry run unless asked to write
`sj import speckit` SHALL print, per feature, the counts of requirements, scenarios and gaps, and SHALL write nothing. With `--write` it SHALL perform the conversion. It SHALL exit 2 if a target path already exists, unless `--force`. With or without `--write`, its output SHALL end with a summary of the features, requirements and scenarios, the unrecognised `FR-`/`AC-` lines and the IDs defined more than once.

#### Scenario: IMP-001 Dry run writes nothing
- **WHEN** `sj import speckit` runs in a repository with `specs/001-chrome-ai-agent/` (6 requirements, 5 scenarios) and `specs/002-history/` (2 requirements, 1 scenario)
- **THEN** it prints the counts for `001-chrome-ai-agent`, and `git status` shows no change
- **AND** the output ends with `summary: 2 features, 8 requirements, 6 scenarios`, `unrecognised FR/AC lines: 0` and `IDs defined more than once: 0`

### Requirement: Finished features become current specs plus an archived change
A feature whose `tasks.md` has no unchecked task SHALL become `<spec_root>/specs/<name>/spec.md`, where `<name>` is the feature folder's name, number included. Its other files (`plan.md` as `design.md`, `research.md`, `data-model.md`, `quickstart.md`, `contracts/`, `checklists/`, `tasks.md`) SHALL be copied to `<spec_root>/changes/archive/<created-date>-<name>/`. `<created-date>` is the spec's `**Created**` date, or today when there is none.

#### Scenario: IMP-002 A finished feature is converted
- **WHEN** `specs/001-chrome-ai-agent/` has all tasks checked and `**Created**: 2026-09-27`
- **THEN** `--write` creates `openspec/specs/001-chrome-ai-agent/spec.md` and `openspec/changes/archive/2026-09-27-001-chrome-ai-agent/` holding `design.md`, `research.md`, `data-model.md`, `quickstart.md`, `contracts/`, `checklists/` and `tasks.md`, byte-identical to their sources

### Requirement: Unfinished features become open changes
A feature with an unchecked task SHALL become `<spec_root>/changes/<name>/`, with `proposal.md`, `specs/<name>/spec.md` as an `## ADDED Requirements` delta, `design.md` from `plan.md`, and its tasks and other files copied unchanged.

#### Scenario: IMP-003 An in-progress feature stays in progress
- **WHEN** `specs/002-history/tasks.md` has 3 unchecked tasks
- **THEN** `openspec/changes/002-history/` is created with an ADDED delta, and `tasks.md` still shows the 3 tasks unchecked

### Requirement: The Spec Kit source folder can be chosen
`sj import speckit` and `sj migrate --from speckit` SHALL accept `--specs <dir>`, a path relative to `--root` or absolute, and read features from the `NNN-<name>/` folders directly under it instead of `<root>/specs`. A folder that doesn't exist or holds no `NNN-<name>/spec.md` SHALL exit 2 and write nothing. Of the chosen folder, the migration SHALL remove only the feature folders it imported, including ones under `.specify/`, and folders left empty by that; it SHALL list them relative to `--root`, and `sj migrate --undo` SHALL restore them. It SHALL exit 2 and change nothing when the folder, with symlinks followed, lies outside `--root`, or when `--specs` is given without `--from speckit`. Its `--diff` preview SHALL read the chosen folder even when `.gitignore` excludes it.

#### Scenario: IMP-012 The import reads features from the chosen folder
- **WHEN** `sj import speckit --root app --specs docs/specs --write` runs from the parent of `app`, a git repository holding `docs/specs/001-chrome-ai-agent/` (all tasks checked, `**Created**: 2026-09-27`) and `specs/002-history/`
- **THEN** `app/openspec/specs/001-chrome-ai-agent/spec.md` and `app/openspec/changes/archive/2026-09-27-001-chrome-ai-agent/design.md` exist, nothing is created for `002-history`, and `git status` shows no modified or deleted file under `docs/specs/`

#### Scenario: IMP-013 A chosen folder without features is an error
- **WHEN** `sj import speckit --specs docs/spec --write` runs where `docs/spec` doesn't exist, or `--specs docs --write` where no `docs/NNN-<name>/spec.md` exists
- **THEN** each exits 2 naming the folder, and `git status` shows no change

#### Scenario: IMP-014 Migrating removes only what it imported from the chosen folder
- **WHEN** `sj migrate --from speckit --specs <absolute path of docs/specs> --write` runs in a repository with `.specify/`, `docs/specs/001-chrome-ai-agent/`, `docs/specs/README.md` and `specs/002-history/`, where `.gitignore` excludes `docs/`
- **THEN** `001-chrome-ai-agent` is imported, the output lists `remove docs/specs/001-chrome-ai-agent/`, `.specify/` and that folder are removed, and `docs/specs/README.md` and `specs/002-history/` are unchanged
- **AND** `sj migrate --undo` then restores `docs/specs/001-chrome-ai-agent/` byte for byte

#### Scenario: IMP-015 Migrating refuses a chosen folder it cannot use
- **WHEN** `sj migrate --from speckit --specs <dir> --write` runs in a repository with `.specify/`, with `<dir>` a missing `docs/spec`, a `docs` holding no feature, `../shared` holding `001-chrome-ai-agent/` outside the project, or a symlink in the project that points there; or `sj migrate --from openspec --specs docs/specs --write` or `sj migrate --undo --specs docs/specs` runs
- **THEN** each exits 2, naming the folder or saying `--specs` needs `--from speckit`, and neither the project, `.specify/` included, nor `../shared` changes

#### Scenario: IMP-016 Migrating imports features kept inside .specify
- **WHEN** `sj migrate --from speckit --specs .specify/specs --write` runs in a repository with `.specify/specs/001-chrome-ai-agent/`
- **THEN** `openspec/specs/001-chrome-ai-agent/spec.md` exists, the output lists `remove .specify/` and no `remove .specify/specs/001-chrome-ai-agent/`, and the run reaches `rollback: sj migrate --undo`

#### Scenario: IMP-017 The diff preview reads an ignored chosen folder
- **WHEN** `sj migrate --from speckit --specs docs/specs --diff` runs in a repository whose `.gitignore` excludes `docs/`, with `docs/specs/001-chrome-ai-agent/`
- **THEN** the diff shows the new `openspec/specs/001-chrome-ai-agent/spec.md`, and nothing changes

### Requirement: The per-file list is behind a flag
`sj import speckit` SHALL print where each feature's source files go only when `--files` is given. The `principles` line SHALL be printed either way, and `--files` SHALL NOT change the `--json` output.

#### Scenario: IMP-018 The per-file list is printed only with --files
- **WHEN** `sj import speckit` runs on `specs/001-chrome-ai-agent/`, once without and once with `--files`
- **THEN** only the run with `--files` prints `specs/001-chrome-ai-agent/plan.md → openspec/changes/archive/2026-09-27-001-chrome-ai-agent/design.md` and `→ openspec/specs/001-chrome-ai-agent/spec.md`
- **AND** both runs print the feature's counts, its `gap` lines, the `principles` line and the summary
- **AND** `sj import speckit --write` without `--files` prints no feature's file line and ends with the same summary
- **AND** `--json` prints the same with and without `--files`

### Requirement: A feature's own files never share a path with what the import writes
A feature folder that holds a file or folder in the way of `proposal.md`, of `specs/<name>/spec.md` when the feature is unfinished, or of `design.md` when it also holds `plan.md`, ignoring ASCII case, SHALL exit 2, naming it, with or without `--write` or `--force`, and nothing SHALL be written or removed.

#### Scenario: IMP-026 A source file in the way of another output stops the import
- **WHEN** `sj migrate --from speckit --write` runs on `specs/001-portal/` holding `spec.md` and, in turn, `plan.md` with `Design.md`, then `proposal.md`, then `specs/001-portal/spec.md` with an open task in `tasks.md`, then a file `specs` with an open task
- **THEN** each run exits 2 naming `specs/001-portal/Design.md`, `specs/001-portal/proposal.md`, `specs/001-portal/specs/001-portal/spec.md` or `specs/001-portal/specs`, and `git status` shows no change
- **AND** `sj import speckit --write --force` on the `plan.md` with `Design.md` folder also exits 2 naming `specs/001-portal/Design.md`, and `git status` shows no change
- **AND** a finished feature holding `design.md` without `plan.md`, and `specs/001-portal/spec.md`, is imported, with both files byte-identical in its archived change folder

### Requirement: Two features never share a path
When two feature folders would write the same path, ignoring ASCII case, `sj import speckit` and `sj migrate --from speckit` SHALL exit 2, naming both folders, with or without `--write` or `--force`, and nothing SHALL be written or removed.

#### Scenario: IMP-027 Only folders that differ in case clash
- **WHEN** `sj migrate --from speckit --write` runs, in turn, on `specs/001-portal/` and `specs/007-portal/` both unfinished, on both finished with different `**Created**` dates, and on a finished `specs/001-portal/` with an unfinished `specs/007-portal/`
- **THEN** the first creates `openspec/changes/001-portal/` and `openspec/changes/007-portal/`, the second `openspec/specs/001-portal/spec.md` and `openspec/specs/007-portal/spec.md`, each time with the scenarios `PORTAL-001` and `PORTAL-002`
- **AND** the third creates `openspec/specs/001-portal/spec.md` and `openspec/changes/007-portal/`, and each change folder's `speckit-spec.txt` is byte-identical to its `spec.md`
- **AND** on a disk that tells them apart, `specs/001-portal/` and `specs/001-Portal/`, both unfinished, exit 2 naming both folders from `sj import speckit` with no flag and with `--write --force`, and from `sj migrate --from speckit` with no flag and with `--write`, and `git status` shows no change
