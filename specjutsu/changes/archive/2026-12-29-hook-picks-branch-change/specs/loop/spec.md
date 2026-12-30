## ADDED Requirements

### Requirement: sj next and session-start take the branch's own change first
When no change is named, `sj next` (also with `--brief` or `--parallel`) and the
session-start line that names the active change SHALL take the first open change, by name, that
belongs to the branch and has an open task, and without one the first open change by name that
has an open task. A change belongs to the branch as the edit hooks decide it, against the
default branch; `--base` does not change which change is taken.

#### Scenario: LOOP-261 Next shows the branch's change
- **WHEN** `main` holds the open change `add-api`, branch `feature` commits the change `fix-token`, both with open tasks, and `sj next`, `sj next --parallel`, `sj next --brief tests` and `sj hook claude session-start` run
- **THEN** the three `sj next` runs are about `fix-token`, and the session-start text has the line `active fix-token: next` followed by its task
- **AND** on a branch from `main` whose one commit touches no change folder, plain `sj next` and session-start name `add-api`
