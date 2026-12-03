## ADDED Requirements

### Requirement: Tasks that make a decision need a scenario
The installed `sj-propose` skill SHALL tell the agent not to mark a task `(no-scenario: …)` when
it makes a decision, naming which source wins, a default or fallback order, and a branch on an
environment variable or flag, and to give it a scenario instead, with an example. The installed
`sj-clarify` skill SHALL tell the agent to read each `(no-scenario: …)` task in the change for
such a decision and to add a scenario for each one it finds.

#### Scenario: SKILL-026 sj-propose refuses no-scenario for a decision
- **WHEN** the installed `sj-propose` skill is read
- **THEN** its tasks.md section says a task that makes a decision is never `(no-scenario: …)`, names `which source wins`, `fallback order` and `environment variable or flag`, and gives the example `the dev server prefers the export when both are set`

#### Scenario: SKILL-027 sj-clarify reads no-scenario tasks for hidden decisions
- **WHEN** the installed `sj-clarify` skill is read
- **THEN** it tells the agent to read each `(no-scenario: …)` task for a hidden decision and to add a scenario for each one

### Requirement: sj-apply reviews no-scenario tasks that edit source
The installed `sj-apply` skill SHALL send every `(no-scenario: …)` task that edits source files to
a fresh reviewer, whatever its stated reason. Its `task-reviewer-prompt.md` SHALL tell the
reviewer, for a task with no scenario, to work from the task line and to report any decision the
diff makes that no scenario describes as a finding.

#### Scenario: SKILL-028 A no-scenario task that edits source goes to a reviewer
- **WHEN** the installed `sj-apply` skill and its `task-reviewer-prompt.md` are read
- **THEN** `sj-apply` says to always review a `(no-scenario: …)` task that edits source files, and the prompt says to use the task line when there is no scenario and to report a decision no scenario describes
