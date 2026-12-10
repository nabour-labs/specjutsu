## MODIFIED Requirements

### Requirement: sj spec check finds gaps between spec and tasks
`sj spec check <change>` SHALL report every scenario the change adds or modifies that no task names, except a scenario marked `[keep]`, every task naming an ID the change and `specs/` do not define, and every `[NEEDS CLARIFICATION: <question>]` marker in the change's files. It SHALL exit 0 when there are none and 1 otherwise.

#### Scenario: SPEC-007 [keep] An uncovered scenario and an open question are reported
- **WHEN** the change adds AUTH-005 and AUTH-006, tasks name only AUTH-005, and `proposal.md` contains `[NEEDS CLARIFICATION: token lifetime?]`
- **THEN** check prints `uncovered AUTH-006` and `clarify token lifetime? (proposal.md:<line>)` and exits 1

#### Scenario: SPEC-085 A keep scenario no task names is not uncovered
- **WHEN** the change modifies AUTH-005 and marks AUTH-006 `[keep]`, and tasks name only AUTH-005
- **THEN** `sj spec check` prints no `uncovered` line, and `sj verify` prints no `uncovered AUTH-006` line
