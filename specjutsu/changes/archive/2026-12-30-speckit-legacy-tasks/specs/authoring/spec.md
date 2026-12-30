## MODIFIED Requirements

### Requirement: sj spec validate checks structure
`sj spec validate` SHALL report, with file and line: a `#### Scenario:` without an ID, a duplicate ID, a scenario with no `WHEN` or no `THEN` step, a requirement with no scenario or no `SHALL`/`MUST`, a delta file whose requirements are outside `## ADDED|MODIFIED|REMOVED|RENAMED Requirements`, a REMOVED requirement without `**Reason**` and `**Migration**`, a MODIFIED or REMOVED requirement whose name matches no requirement in `specs/`, and a task line that names no scenario ID and is not marked `(no-scenario: <reason>)`, except a task whose text after the checkbox is a line of its change's `legacy-tasks.txt`. It SHALL exit 0 when clean and 1 otherwise. `--strict` SHALL also fail on warnings.

#### Scenario: SPEC-004 [keep] A scenario without THEN is reported
- **WHEN** a delta scenario AUTH-005 has a WHEN line and no THEN line
- **THEN** validate prints `AUTH-005 has no THEN step (<file>:<line>)` and exits 1

#### Scenario: SPEC-005 [keep] MODIFIED must name an existing requirement
- **WHEN** a delta has `## MODIFIED Requirements` › `### Requirement: Login flow` and `specs/auth/spec.md` has no requirement named `Login flow`
- **THEN** validate reports `MODIFIED requirement not found: Login flow`

#### Scenario: SPEC-006 [keep] A task without a scenario ID is reported
- **WHEN** `tasks.md` has `- [ ] 2.1 Wire up the router` with no ID and no `(no-scenario: …)` marker
- **THEN** validate reports that task with its line

#### Scenario: SPEC-120 A legacy task is skipped and a new one is not
- **WHEN** a change's `legacy-tasks.txt`, with CRLF line endings, holds the line `T001 Set up`, and its `tasks.md` has `- [x] T001 Set up` and `- [ ] T002 Wire up the router`
- **THEN** validate reports `task names no scenario: T002 Wire up the router` with its line, and nothing for `T001`
- **AND** `- [ ] T001 Set up the router`, a reworded copy, is reported as `task names no scenario: T001 Set up the router`
- **AND** with `- [x] T001 Set up` as the only task, `sj spec approve <change>` records the approval
