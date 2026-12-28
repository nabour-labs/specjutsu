## MODIFIED Requirements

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

## ADDED Requirements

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
