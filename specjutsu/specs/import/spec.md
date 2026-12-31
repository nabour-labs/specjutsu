# import Specification

## Purpose
Convert spec folders written by other spec-driven tools into the specjutsu layout without losing content, so a project can switch tools in one reviewable commit.

## Requirements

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

### Requirement: Finished features become current specs plus an archived change
A finished feature SHALL become `<spec_root>/specs/<name>/spec.md`, where `<name>` is the feature folder's name, number included. A feature is finished when its `tasks.md` has no unchecked task, when its spec's status is done, or with `--history`. Its other files (`plan.md` as `design.md`, `research.md`, `data-model.md`, `quickstart.md`, `contracts/`, `checklists/`, `tasks.md`) SHALL be copied to `<spec_root>/changes/archive/<created-date>-<name>/`. `<created-date>` is the date on the spec's `**Created**:` or `**Created:**` line before the first `##` heading, or today when there is none.

#### Scenario: IMP-002 A finished feature is converted
- **WHEN** `specs/001-chrome-ai-agent/` has all tasks checked and `**Created**: 2026-09-27`
- **THEN** `--write` creates `openspec/specs/001-chrome-ai-agent/spec.md` and `openspec/changes/archive/2026-09-27-001-chrome-ai-agent/` holding `design.md`, `research.md`, `data-model.md`, `quickstart.md`, `contracts/`, `checklists/` and `tasks.md`, byte-identical to their sources

### Requirement: Unfinished features become open changes
A feature that isn't finished SHALL become `<spec_root>/changes/<name>/`, with `proposal.md`, `specs/<name>/spec.md` as an `## ADDED Requirements` delta, `design.md` from `plan.md`, and its tasks and other files copied unchanged.

#### Scenario: IMP-003 An in-progress feature stays in progress
- **WHEN** `specs/002-history/tasks.md` has 3 unchecked tasks
- **THEN** `openspec/changes/002-history/` is created with an ADDED delta, and `tasks.md` still shows the 3 tasks unchecked

### Requirement: Stories and acceptance scenarios become requirements and scenarios
Each `### User Story N - <title>` SHALL become `### Requirement: <title>`, with the story text as its description and a `SHALL` sentence derived from it. Each numbered acceptance item `**Given** …, **When** …, **Then** …` SHALL become `#### Scenario: <ID> <name>` with steps `- **GIVEN** …`, `- **WHEN** …`, `- **THEN** …`. The name is `US<N>.<M>` followed by the When clause, cut at 60 characters at a word boundary. IDs follow the `ids` rules.

#### Scenario: IMP-004 An acceptance scenario keeps all three clauses
- **WHEN** User Story 1 "Connect my Claude account with an API key" has item 2 `**Given** the user is in Settings, **When** they enter a valid key and save, **Then** the extension verifies it and shows a "Connected" status`
- **THEN** the spec has `#### Scenario: CHROMEAIAGENT-002 US1.2 they enter a valid key and save` with GIVEN, WHEN and THEN steps holding those clauses verbatim

### Requirement: Functional requirements are kept and their gaps listed
Each `**FR-NNN**: <text>` line outside a code fence SHALL become `### Requirement: FR-NNN <first clause>` with the full text as its description. An FR with no scenario SHALL be listed as `gap FR-NNN (no scenario)` in the import output and marked `[NEEDS CLARIFICATION: add a scenario for FR-NNN]` in the spec.

#### Scenario: IMP-005 An FR without a scenario is flagged
- **WHEN** the feature has `**FR-007**: System MUST store keys encrypted at rest` and no acceptance scenario covers it
- **THEN** the output lists `gap FR-007 (no scenario)`, and `sj spec check` on the result reports the clarification marker

#### Scenario: IMP-024 A fenced FR line is not a requirement
- **WHEN** `### Functional Requirements` holds `- **FR-001**: System MUST sign in.` and, inside a code fence, `- **FR-999**: An example.`
- **THEN** the spec has a requirement for `FR-001` and none for `FR-999`, and the output lists no `gap FR-999`

### Requirement: Clarifications, edge cases and principles are preserved
The `## Clarifications` and `### Edge Cases` sections SHALL be copied verbatim into the change's `proposal.md`. `.specify/memory/constitution.md` SHALL be copied to `<spec_root>/principles.md`. The import SHALL NOT delete or modify any file under `specs/`, the folder `--specs` names, or `.specify/`.

#### Scenario: IMP-006 Sources are untouched and principles kept
- **WHEN** `sj import speckit --write` completes
- **THEN** `openspec/principles.md` equals `.specify/memory/constitution.md`, and `git status` shows no modified or deleted file under `specs/` or `.specify/`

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

### Requirement: Unused FR and AC lines are listed
A definition line is a line of a feature's `spec.md`, outside code fences, that starts, after any indentation, heading marks, list marker (`-`, `*`, `+` or `1.`), checkbox, table pipe or bold marks, with an ID `FR-<digits>` or `AC-<digits>` (with any lowercase suffix) that is bold, in a heading, in a table row's first cell, or followed, after an optional parenthesised note, by `:` or a spaced dash. The summary SHALL count every definition line that the import turned into neither a requirement nor a scenario, except a table row whose ID another definition line outside a table names, and SHALL list their line numbers by file, consecutive numbers joined as `<first>-<last>`.

#### Scenario: IMP-019 Unrecognised FR and AC lines are listed by file and line
- **WHEN** `specs/001-portal/spec.md` holds `### FR-001 Own leads only` on line 5, `**AC-001**: …` on line 9 and the indented `  - AC-002: …` on line 10
- **THEN** the summary says `unrecognised FR/AC lines: 3`, followed by `  specs/001-portal/spec.md:5,9-10`

#### Scenario: IMP-020 Used lines and mentions are not listed
- **WHEN** a spec holds an imported `- **FR-001**: …` under `### Functional Requirements`, an imported acceptance item naming `(FR-001)`, the lines `- FR-001 and FR-002 are out of scope` and `FR-003 applies here`, and `- **FR-009:** …` inside a code fence
- **THEN** the summary says `unrecognised FR/AC lines: 0`
- **AND** a table row `| FR-001 | US1 |` added to that spec is not listed, a table row `| FR-004 | US1 |` whose ID nothing else defines is, and `IDs defined more than once: 0` stays

### Requirement: IDs defined twice in a feature are listed
The summary SHALL count each ID that two or more definition lines of one feature's `spec.md` name, whether or not the import used them, and SHALL list it with its file and line numbers, joined the same way. A table row SHALL NOT count, and the same ID in two features SHALL NOT count.

#### Scenario: IMP-021 An ID defined twice in a feature is listed
- **WHEN** `specs/001-portal/spec.md` defines `FR-001` in `### FR-001 …` headings on lines 5 and 7, and `specs/002-other/spec.md` defines `FR-001` once
- **THEN** the summary says `IDs defined more than once: 1`, followed by `  FR-001 specs/001-portal/spec.md:5,7`

### Requirement: The JSON plan carries the findings
`sj import speckit --json` SHALL give each feature `unrecognised`, the line numbers the summary lists for it, and `duplicates`, each with `id` and `lines`.

#### Scenario: IMP-022 JSON lists unrecognised lines and duplicate IDs
- **WHEN** `sj import speckit --json` runs on a feature whose `spec.md` has the headings `### FR-001 …` on lines 5 and 7
- **THEN** that feature has `"unrecognised": [5, 7]` and `"duplicates": [{"id": "FR-001", "lines": [5, 7]}]`

### Requirement: The source spec is kept whole
The import SHALL copy each feature's `spec.md`, byte for byte, to `speckit-spec.txt` in the feature's change folder: `<spec_root>/changes/archive/<created-date>-<name>/` for a finished feature, `<spec_root>/changes/<name>/` for an unfinished one. A feature folder that already holds a root file named `speckit-spec.txt`, ignoring ASCII case, SHALL exit 2, naming it, and nothing SHALL be written or removed.

#### Scenario: IMP-023 Text the conversion drops survives in a copy of spec.md
- **WHEN** `sj migrate --from speckit --write` runs on a finished and an unfinished feature whose `spec.md` each hold text before the first `###` of `## User Scenarios & Testing` and of `## Requirements`, a `---` line, an acceptance item wrapped onto a second line with words before its **Given**, a numbered item with no clauses, and a note after the acceptance items, one of the two with a BOM and CRLF line endings
- **THEN** each feature's change folder holds `speckit-spec.txt` byte-identical to the `spec.md` it was imported from, and the source folders are removed
- **AND** `sj spec check` on the unfinished one lists a `[NEEDS CLARIFICATION: …]` marker of its acceptance item once, for `specs/<name>/spec.md`

#### Scenario: IMP-025 A source file that would overwrite the copy stops the import
- **WHEN** `sj migrate --from speckit --write` runs on `specs/001-portal/` holding `spec.md` and `SPECKIT-SPEC.txt`
- **THEN** it exits 2 naming `specs/001-portal/SPECKIT-SPEC.txt`, and `git status` shows no change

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

### Requirement: A done status finishes a feature
The spec's status SHALL be read from the first line that starts `**Status**:` or `**Status:**` before the first `##` heading of `spec.md`, outside code fences. It is done when its value doesn't start with `[ ]` or `~~` and, after any leading characters that are neither letters nor digits, is `Complete`, `Completed`, `Done`, `Implemented`, `Shipped`, `Released` or `Merged`, in any casing, followed by the end of the line or, after any spaces, by a `YYYY-MM-DD` date or a character that is neither a letter nor a digit. A done status SHALL make the feature finished whatever its tasks say. Any other status SHALL NOT change the outcome.

#### Scenario: IMP-030 A complete feature with open tasks is history
- **WHEN** `specs/001-portal/spec.md` holds `**Created**: 2026-09-27` and `**Status**: Complete`, its `tasks.md` has `- [ ] T002 Ship it`, and `sj import speckit --write` runs
- **THEN** it prints `001-portal  finished`, and creates `openspec/specs/001-portal/spec.md` and no `openspec/changes/001-portal/`
- **AND** `openspec/changes/archive/2026-09-27-001-portal/tasks.md` is byte-identical to its source

#### Scenario: IMP-031 Every done word and header form counts
- **WHEN** `sj import speckit --json` runs on features with an open task each and the header lines `**Status:** Completed`, `**Status**: done`, `**Status**: ✅ Implemented (v1.2)`, `**Status**: **Shipped**`, `**Status**: Released - 2026-05-01`, `**Status**: Completed 2026-05-01` and `**Status**: MERGED.`, one of the files with a BOM and CRLF line endings
- **THEN** each feature has `"finished": true`

#### Scenario: IMP-032 Any other status leaves the task boxes to decide
- **WHEN** `sj import speckit --json` runs on features with an open task each and, in turn, `**Status**: Draft`, `**Status**: In Progress`, `**Status**: Complete pending review`, `**Status**: Not implemented`, `**Status**: Draft | Complete`, `**Status**: [ ] Done`, `**Status**: ~~Done~~ Reopened`, `**Status**: Done in part`, `**Status**: Draft` followed by `**Status**: Done`, `**Status**: Done` only below the first `##` heading, `**Status**: Done` only inside a code fence in the header, and no status line
- **THEN** each of them has `"finished": false`
- **AND** a feature imported with them with `**Status**: Complete` and an open task has `"finished": true`, and one with `**Status**: Draft` and every task checked has `"finished": true`

#### Scenario: IMP-037 A colon inside the bold dates the archive too
- **WHEN** `sj import speckit --write` runs on `specs/001-portal/` whose header holds `**Created:** 2026-05-01` and `**Status:** Completed`, with an open task
- **THEN** `openspec/changes/archive/2026-05-01-001-portal/tasks.md` exists

### Requirement: --history imports every feature as finished
`sj import speckit` and `sj migrate --from speckit` SHALL accept `--history`, which makes every feature finished, whatever its tasks and status say, in the dry run, `--diff`, `--write` and `--json`. `tasks.md` SHALL be copied unchanged. `--history` without `--from speckit` SHALL exit 2 from `sj migrate` and change nothing.

#### Scenario: IMP-033 Every feature is imported as history
- **WHEN** `sj import speckit --history --write` runs on `specs/001-portal/` with `**Status**: In Progress` and an open task, and `specs/002-history/` with 3 unchecked tasks
- **THEN** it prints `001-portal  finished` and `002-history  finished`, both have `openspec/specs/<name>/spec.md` and an archived change whose `tasks.md` is byte-identical to its source, and `sj status` lists no open change
- **AND** `sj import speckit --history` without `--write` prints both as `finished` and writes nothing, and `--history --json` gives both `"finished": true`
- **AND** `sj import speckit --specs docs/specs --history` on a `docs/specs/003-export/` with an open task prints `003-export  finished`

#### Scenario: IMP-034 Migrating imports every feature as history
- **WHEN** `sj migrate --from speckit --history --write` runs on `specs/001-portal/` with an open task
- **THEN** its line says `(finished,`, `openspec/specs/001-portal/spec.md` exists, `openspec/changes/001-portal/` doesn't, and `specs/001-portal/` is removed
- **AND** `sj migrate --undo` restores `specs/001-portal/` byte for byte

#### Scenario: IMP-035 The diff preview shows the history layout
- **WHEN** `sj migrate --from speckit --history --diff` runs on `specs/001-portal/` with an open task
- **THEN** the diff creates `openspec/specs/001-portal/spec.md` and nothing under `openspec/changes/001-portal/`, and nothing changes
- **AND** `sj migrate --from speckit --specs docs/specs --history --diff` on a `docs/specs/003-export/` with an open task creates `openspec/specs/003-export/spec.md` and nothing under `openspec/changes/003-export/`

#### Scenario: IMP-036 --history without Spec Kit is refused
- **WHEN** `sj migrate --from openspec --history --write` or `sj migrate --undo --history` runs
- **THEN** each exits 2 saying `` `--history` needs `--from speckit` ``, and nothing changes

### Requirement: Imported tasks are marked as legacy
For each unfinished feature, `sj import speckit` and `sj migrate --from speckit` SHALL write `legacy-tasks.txt` into the feature's change folder, holding, one per line and in file order, the text after the checkbox of every `tasks.md` task that names no scenario ID and holds no `(no-scenario:` marker. `tasks.md` SHALL still be copied unchanged. No list SHALL be generated for a finished feature or one without such a task. An unfinished feature folder that already holds a root file named `legacy-tasks.txt`, ignoring ASCII case, SHALL exit 2, naming it, with or without `--write` or `--force`, and nothing SHALL be written or removed.

#### Scenario: IMP-038 Imported tasks don't fail validate
- **WHEN** `sj import speckit --write` runs on an unfinished `specs/002-history/` whose `tasks.md`, with CRLF line endings and a BOM, starts with `- [x] T001 Set up` and also holds `- [ ] T002 [US1] Ship it`, `- [ ] T003 Cover HISTORY-001` and `- [ ] T004 Notes (no-scenario: docs)`, and on a finished `specs/001-chrome-ai-agent/`
- **THEN** `openspec/changes/002-history/legacy-tasks.txt` holds the lines `T001 Set up` and `T002 [US1] Ship it` only, and `tasks.md` there is byte-identical to its source
- **AND** `sj spec validate` prints no `task names no scenario`
- **AND** no other folder under `openspec/changes/`, archived ones included, holds a `legacy-tasks.txt`
- **AND** an unfinished feature whose only open task names a scenario gets no `legacy-tasks.txt`
- **AND** `sj migrate --from speckit --write` on the same two features writes the same `legacy-tasks.txt`

#### Scenario: IMP-039 A source file in the way of the task list stops the import
- **WHEN** `sj import speckit`, with no flag and with `--write --force`, runs on an unfinished `specs/002-history/` that holds `Legacy-Tasks.txt`
- **THEN** each exits 2 naming `specs/002-history/Legacy-Tasks.txt`, and `git status` shows no change
- **AND** `sj migrate --from speckit --write` on the same folder also exits 2 naming it, and `git status` shows no change
- **AND** a finished feature holding `legacy-tasks.txt` is imported, with that file byte-identical in its archived change folder

### Requirement: The import can write the trace baseline
`sj import speckit --write --baseline` SHALL, after converting, add to `<spec_root>/trace-baseline.txt` a `gap <ID>` line for each scenario of the finished features it imported that has no linked test, and an `orphan` line for each orphan `sj trace` lists. It SHALL keep every line already there, stale ones included, and write the file as `sj trace --write-baseline` does, sorted. It SHALL NOT add a gap of an unfinished feature or of a spec it did not import. Before the summary it SHALL print how many entries it added and how many the file holds, then the `Specjutsu-Exempt: config` trailer to commit them with. With nothing to add it SHALL print `baseline: nothing to add` and no trailer, and SHALL NOT create or change the file.

#### Scenario: IMP-045 The baseline covers finished features and orphans
- **WHEN** `sj import speckit --write --baseline` runs on a finished `specs/001-portal/` with two acceptance items and an unfinished `specs/002-history/` with one, in a cargo project with `openspec/specs/auth/spec.md` holding an untested `AUTH-001` and `tests/portal.rs` holding `portal_001_signs_in` and `portal_009_old`
- **THEN** `openspec/trace-baseline.txt` holds exactly `gap PORTAL-002` and `orphan PORTAL-009 tests/portal.rs portal_009_old`, in that order
- **AND** the output holds `baseline: 2 entries added, 2 in total → openspec/trace-baseline.txt`, then `commit with the trailer: Specjutsu-Exempt: config — adopt trace baseline`, both before `summary:`
- **AND** `sj trace` then lists the gaps `AUTH-001` and `HISTORY-001` only

#### Scenario: IMP-046 Lines already in the baseline are kept
- **WHEN** `openspec/trace-baseline.txt` holds `gap OLD-001`, which is stale, then `gap AUTH-001`, and `sj import speckit --write --baseline` runs on a finished `specs/001-portal/` with one untested scenario
- **THEN** the file holds `gap AUTH-001`, `gap OLD-001` and `gap PORTAL-001`, in that order, and the output holds `baseline: 1 entry added, 3 in total → openspec/trace-baseline.txt`

#### Scenario: IMP-049 With nothing to add the file is left alone
- **WHEN** `sj import speckit --write --baseline` runs on a finished `specs/001-portal/` whose one scenario `tests/portal.rs` covers with `portal_001_signs_in`, once where `openspec/trace-baseline.txt` holds `gap OLD-002` then `gap OLD-001`, and once where there is no baseline file
- **THEN** each prints `baseline: nothing to add` and no trailer line, the first leaves the file byte-identical and the second creates none

### Requirement: A baseline that can't be written stops the import first
`sj import speckit --baseline` without `--write` SHALL exit 2. With `--write --baseline` it SHALL exit 2 and write nothing when `trace-baseline.txt` can't be parsed, naming the file and the line, or when a test file or the `[shared]` specs can't be read.

#### Scenario: IMP-047 A refused baseline writes nothing
- **WHEN** `sj import speckit --baseline` runs without `--write`; `--write --baseline` runs where `openspec/trace-baseline.txt` holds the line `bogus`; where `specjutsu.toml` has a `[shared]` table naming a missing folder; and, on Unix, where a test file has no read permission
- **THEN** the first exits 2 saying `--write` is required, the second exits 2 naming `trace-baseline.txt` and `line 1`, the others exit 2 naming the folder and the test file, and `git status` shows no change after any of them

### Requirement: A baseline is not written over a re-import
Re-importing a feature gives its scenarios new IDs, so tests linked before would be accepted as orphans. `sj import speckit --write --baseline` SHALL exit 2 and write nothing, with or without `--force`, when an imported feature already has `<spec_root>/specs/<name>/spec.md` or `<spec_root>/changes/<name>/specs/<name>/spec.md`, naming that file. A `--force` import that overwrites only other files SHALL NOT be refused.

#### Scenario: IMP-050 A re-import is refused
- **WHEN** `--write --force --baseline` runs in three repositories, each holding one feature imported before with `--write`: a finished `specs/001-portal/`, an unfinished `specs/002-history/`, and a `specs/002-history/` imported while unfinished whose tasks have since all been checked
- **THEN** each exits 2 and changes no file, naming `openspec/specs/001-portal/spec.md` in the first and `openspec/changes/002-history/specs/002-history/spec.md` in the other two
- **AND** `--write --force --baseline` on a `specs/001-portal/` with one untested scenario whose only existing target is `openspec/principles.md` succeeds, and the baseline holds `gap PORTAL-001`

### Requirement: The JSON plan reports the baseline
With `--baseline`, `sj import speckit --json` SHALL hold `baseline`, with `added`, the number of entries added, and `entries`, the number the file then holds, 0 when there is none. Without `--baseline` it SHALL NOT hold `baseline`.

#### Scenario: IMP-048 JSON carries the baseline counts
- **WHEN** `sj import speckit --write --baseline --json` runs on a finished feature with one untested scenario and no baseline, and the same import runs with `--write --force --json` in another copy of the repository without `--baseline`
- **THEN** the first holds `"baseline": {"added": 1, "entries": 1}` and the second holds no `baseline` key
- **AND** `--write --baseline --json` on a finished feature whose scenario has a test, with no baseline file, holds `"baseline": {"added": 0, "entries": 0}`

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
