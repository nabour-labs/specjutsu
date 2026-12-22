## MODIFIED Requirements

### Requirement: Subagents finish their background work before they report
The installed `sj-apply/test-writer-prompt.md`, `implementer-prompt.md` and `single-prompt.md` SHALL
each tell the subagent, before it sends its report, to wait for or stop every background run, watch
and timer it started, not only `sj test` runs. Each SHALL tell it to start nothing to wait for a
run, to wait by ending its turn without a report until the run's completion notice arrives, or by
running the command in the foreground when its tool sends no such notice, and to treat a run as
ended only on that notice or the run's exit. The rule that a background `sj test` run is waited for
and its output read SHALL stay in all three.

#### Scenario: SKILL-137 A subagent reports only once its background runs have ended
- **WHEN** the installed `sj-apply/test-writer-prompt.md`, `implementer-prompt.md` and `single-prompt.md` are read
- **THEN** the `## Report` section of each says, ahead of the status lines, "Before you send the report, wait for or stop every background run, watch and timer you started, not only `sj test` runs"

#### Scenario: SKILL-138 [keep] A background sj test run is still waited for
- **WHEN** the installed `sj-apply/test-writer-prompt.md`, `implementer-prompt.md` and `single-prompt.md` are read
- **THEN** the `sj test` rule of each says "If a run moves to the background, wait for it and read its output"

#### Scenario: SKILL-146 A subagent waits by ending its turn
- **WHEN** the `## Rules` section of the installed `sj-apply/test-writer-prompt.md`, `implementer-prompt.md` and `single-prompt.md` is read
- **THEN** each says "Start nothing to wait for a run: no monitor, timer, `sleep` or process watch", then "To wait, end your turn without a report and go on when the run's completion notice arrives", then "If your tool sends no such notice, run the command in the foreground"

#### Scenario: SKILL-147 Only its own notice or exit ends a run
- **WHEN** the `## Rules` section of the installed `sj-apply/test-writer-prompt.md`, `implementer-prompt.md` and `single-prompt.md` is read
- **THEN** each says "A run has ended only when its own completion notice or exit says so, not when a line of its output looks final"

## ADDED Requirements

### Requirement: The controller waits for a subagent's background work
The installed `sj-apply/SKILL.md` SHALL tell the controller not to count any subagent's report, a
reviewer's included, while the app shows that subagent's background work still running, to wait for
its next notice instead, and to have the subagent stop a timer or watch that is all it has left.

#### Scenario: SKILL-148 A report doesn't count while its sender's work is running
- **WHEN** the **Subagents.** paragraph at the top of the installed `sj-apply/SKILL.md` is read
- **THEN** it says "A subagent's report doesn't count while the app shows its background work still running: wait for its next notice", then "If only a timer or watch is left, tell the subagent to stop it"

### Requirement: The rules for tasks with no scenario have their own file
specjutsu SHALL ship `sj-apply/no-scenario-tasks.md` with every rule the `## Tasks with no scenario`
section of `sj-apply/SKILL.md` had, word for word. That section SHALL tell the controller to read
the file before such a task and SHALL keep the rule that one that edits source files is always
reviewed.

#### Scenario: SKILL-149 No rule for a task with no scenario is lost in the move
- **WHEN** `sj init --agents claude,codex` runs and the installed `sj-apply/SKILL.md` and `no-scenario-tasks.md` are read
- **THEN** both `.claude/skills/sj-apply/` and `.agents/skills/sj-apply/` have `no-scenario-tasks.md`, holding word for word (line breaks aside) both paragraphs that `SKILL.md`'s `## Tasks with no scenario` section had at commit b3fdf72f, from "Dispatch a `(no-scenario: …)` task without the test steps" to "redo the task from step 1."; and that section of `SKILL.md` says "Before a `(no-scenario: …)` task, read `no-scenario-tasks.md`" and "Always review a `(no-scenario: …)` task that edits source files, whatever its stated reason"
