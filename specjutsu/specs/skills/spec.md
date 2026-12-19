# skills Specification

## Purpose
Provide one lean set of agent skills that covers spec-driven work from idea to merge, built on `sj` commands, replacing Superpowers, OpenSpec and Spec Kit skills and commands.

## Requirements

### Requirement: The skill set covers every replaced workflow
specjutsu SHALL ship the skills `sj-explore`, `sj-propose`, `sj-clarify`, `sj-principles`, `sj-apply`, `sj-debug`, `sj-review`, `sj-verify`, `sj-finish` and `sj-onboard`. `skills/COVERAGE.md` SHALL map every Superpowers skill (except `writing-skills` and `using-superpowers`), every OpenSpec workflow command, and every Spec Kit command to exactly one of them.

#### Scenario: SKILL-001 Coverage is complete
- **WHEN** the coverage check reads `skills/COVERAGE.md` and the lists of Superpowers skills, OpenSpec commands (explore, propose, apply, archive, sync, update, onboard) and Spec Kit commands (constitution, specify, clarify, plan, tasks, analyze, checklist, implement)
- **THEN** every listed item maps to one existing `sj-*` skill, and the check fails naming any item that is missing

### Requirement: Skills are small and well-formed
Each skill SHALL be a `SKILL.md` with `name` and `description` frontmatter, a description that says when to use it, and a body of at most 6,000 bytes. A skill folder MAY also hold reference files, `*.md` files next to `SKILL.md`, each at most 8,000 bytes. `SKILL.md` SHALL name every reference file in its folder, and every `*.md` file name that `SKILL.md` names SHALL exist in the folder. Skills and reference files SHALL NOT name `openspec`, `specify`, `/speckit` or `superpowers:` commands.

#### Scenario: SKILL-002 An oversized or foreign skill fails the check
- **WHEN** `sj-propose` grows to 7,000 bytes, or `sj-apply` tells the agent to run `openspec status`
- **THEN** the skill check fails naming the skill and the rule

#### Scenario: SKILL-010 A missing, unnamed or oversized reference fails the check
- **WHEN** `sj-debug/SKILL.md` names `root-cause-tracing.md` but the folder has no such file, the folder holds `notes.md` that `SKILL.md` never names, and the folder holds `defense-in-depth.md` of 9,000 bytes
- **THEN** the skill check reports `sj-debug: names missing reference root-cause-tracing.md`, `sj-debug: reference notes.md is not named in SKILL.md` and `sj-debug: reference defense-in-depth.md is 9000 bytes (limit 8000)`

### Requirement: Skills drive work through sj commands
`sj-apply` SHALL take each task from `sj next`, write the failing test first, and run `sj test <ID>` to record red, then green, before `sj task done`. `sj-debug` SHALL reproduce a bug as a failing test linked to a scenario before any fix. `sj-verify` SHALL run `sj verify` and treat any problem line as not done. `sj-finish` SHALL run `sj verify`, then `sj spec archive`, then open the PR. `sj-propose` SHALL end with `sj spec validate` and `sj spec check` clean. `sj-clarify` SHALL resolve each `[NEEDS CLARIFICATION]` marker that `sj spec check` reports.

#### Scenario: SKILL-003 Each skill names its required commands
- **WHEN** the skill check reads the skills
- **THEN** `sj-apply` names `sj next`, `sj test` and `sj task done`; `sj-debug` names `sj test`; `sj-verify` and `sj-finish` name `sj verify`; `sj-finish` names `sj spec archive`; `sj-propose` names `sj spec new`, `sj spec validate` and `sj spec check`; and `sj-clarify` names `sj spec check`

### Requirement: Principles are part of planning and review
`sj-propose` and `sj-review` SHALL read `<spec_root>/principles.md` when it exists, and record any deviation from a principle, with its reason, in the change's `design.md`. `sj-principles` SHALL create or amend that file.

#### Scenario: SKILL-004 Planning and review reference the principles file
- **WHEN** the skill check reads `sj-propose` and `sj-review`
- **THEN** both name `principles.md` and the design-deviation rule

### Requirement: sj-onboard walks a first change end to end
`sj-onboard` SHALL guide a new user through one complete change on a toy scenario in a scratch change named `sj-onboard-demo`: `sj spec new`, one scenario, `sj test <ID>` red, the smallest code to make it green, `sj test <ID>` green, `sj task done`, and `sj verify`. It SHALL explain each step in one or two sentences before running it. At the end it SHALL remove the scratch change folder, its test and its code, and SHALL NOT run `sj spec archive` on it, so `specs/` is unchanged. It SHALL refuse to start when a change named `sj-onboard-demo` already exists or the working tree has uncommitted changes, and say why.

#### Scenario: SKILL-005 Onboard names the full loop
- **WHEN** the skill check reads `skills/sj-onboard/SKILL.md`
- **THEN** it names `sj spec new`, `sj test`, `sj task done` and `sj verify` in that order, and the scratch change `sj-onboard-demo`

#### Scenario: SKILL-006 Onboard cleans up after itself
- **WHEN** the skill check reads `skills/sj-onboard/SKILL.md`
- **THEN** it tells the agent to delete `changes/sj-onboard-demo/` and the demo test and code at the end, and it does not tell the agent to run `sj spec archive`

#### Scenario: SKILL-007 Onboard refuses a dirty start
- **WHEN** the skill check reads `skills/sj-onboard/SKILL.md`
- **THEN** it tells the agent to stop when `git status` shows uncommitted changes or `changes/sj-onboard-demo/` exists, and it passes the size and naming rules of SKILL-002

### Requirement: The specjutsu skill sets up a project from nothing
specjutsu SHALL ship a setup skill, `skills/specjutsu/SKILL.md`, for an agent that may not have `sj` yet. It SHALL follow the size and naming rules of SKILL-002. It SHALL name, in this order: `sj --version` to check for `sj`, `install.sh` to install it, `sj adopt` for an existing project, `sj init --agents` to install the agent adapters, `sj doctor` and `sj status`. It SHALL name `cargo install specjutsu` for platforms the script does not cover. It SHALL NOT be embedded in the agent adapters: `sj init --agents` installs only the `sj-*` skills.

#### Scenario: SKILL-008 The setup skill names the setup steps in order
- **WHEN** the setup check reads `skills/specjutsu/SKILL.md`
- **THEN** it names `sj --version`, `install.sh`, `sj adopt`, `sj init --agents`, `sj doctor` and `sj status` in that order and names `cargo install specjutsu`, and the check fails naming the first step that is missing or out of order

### Requirement: The setup skill asks before installing and keeps existing config
The setup skill SHALL tell the agent to ask the user before installing `sj`, and to keep an existing `specjutsu.toml` rather than replace it. It SHALL NOT tell the agent to pass `--force`.

#### Scenario: SKILL-009 The setup skill never forces
- **WHEN** the setup check reads a setup skill that tells the agent to run `sj init --force`, or that never mentions asking the user or an existing `specjutsu.toml`
- **THEN** the check fails naming `specjutsu` and the rule

### Requirement: sj-apply reviews every task with a fresh subagent
`sj-apply` SHALL send each task, sequential or `[P]`, to an implementer subagent using `implementer-prompt.md`, then to a fresh task-reviewer subagent using `task-reviewer-prompt.md`. Findings SHALL go back to the implementer and then to a fresh re-reviewer using `re-review-prompt.md`, for at most 3 rounds before the agent asks the user. Only the main agent SHALL run `sj task done`, and only after the reviewer approves. When every task is done and the `review:` line lists `final`, `sj-apply` SHALL run `sj-review` over the whole change in a fresh subagent.

#### Scenario: SKILL-011 sj-apply names the per-task review loop
- **WHEN** the skill check reads an `sj-apply` that has the main agent review the diffs itself, names no `task-reviewer-prompt.md` or `re-review-prompt.md`, and gives no round limit
- **THEN** the check reports `sj-apply: does not name task-reviewer-prompt.md`, `sj-apply: does not name re-review-prompt.md`, `sj-apply: does not send each task to a fresh reviewer subagent` and `sj-apply: does not limit the fix loop to 3 rounds`, and the shipped `sj-apply` reports none of them

#### Scenario: SKILL-012 The task reviewer works from evidence, not the implementer's report
- **WHEN** the skill check reads a `task-reviewer-prompt.md` that passes on the implementer's summary and never names `sj verify`
- **THEN** the check reports `sj-apply: task-reviewer-prompt.md does not name sj verify` and `sj-apply: task-reviewer-prompt.md does not say to ignore the implementer's report`; the shipped prompt names the scenario text, `git diff`, `sj verify`, the question whether the test fails without the change, and the verdicts `APPROVED` and `CHANGES_REQUESTED`

#### Scenario: SKILL-013 The implementer reports a status and never closes the task
- **WHEN** the skill check reads an `implementer-prompt.md` that tells the implementer to run `sj task done`
- **THEN** the check reports `sj-apply: implementer-prompt.md runs sj task done`; the shipped prompt names `sj test` and the statuses `DONE`, `DONE_WITH_CONCERNS`, `BLOCKED` and `NEEDS_CONTEXT`

### Requirement: Discipline skills carry their techniques
`sj-apply`, `sj-debug` and `sj-verify` SHALL each have a `## Rationalizations` section and a `## Red flags` section. `sj-apply` SHALL name `writing-good-tests.md`. `sj-debug` SHALL name `root-cause-tracing.md`, `defense-in-depth.md` and `condition-based-waiting.md`, and SHALL tell the agent to question the design after 3 failed fixes. `sj-verify` SHALL tell the agent that a subagent's report is not evidence.

#### Scenario: SKILL-014 A discipline skill without its sections fails the check
- **WHEN** the skill check reads an `sj-debug` with no `## Red flags` heading and an `sj-verify` with no `## Rationalizations` heading
- **THEN** the check reports `sj-debug: has no ## Red flags section` and `sj-verify: has no ## Rationalizations section`

#### Scenario: SKILL-015 sj-debug names its techniques and the three-fix rule
- **WHEN** the skill check reads an `sj-debug` that names neither `condition-based-waiting.md` nor a limit of 3 failed fixes
- **THEN** the check reports `sj-debug: does not name condition-based-waiting.md` and `sj-debug: does not question the design after 3 failed fixes`

#### Scenario: SKILL-016 sj-verify does not trust a subagent's report
- **WHEN** the skill check reads an `sj-verify` that never says a subagent's report is not evidence
- **THEN** the check reports `sj-verify: does not say a subagent's report is not evidence`

### Requirement: Coverage names where each technique lives
Each Superpowers row in `skills/COVERAGE.md` SHALL have a `Depth` column naming a file in its skill's folder, `SKILL.md` or a reference file, that covers the item. Rows for OpenSpec and Spec Kit MAY leave it empty.

#### Scenario: SKILL-017 A depth file that doesn't exist fails the check
- **WHEN** the Superpowers row `systematic-debugging` maps to `sj-debug` with depth `root-cause.md`, which `sj-debug/` doesn't have, and the row `verification-before-completion` has an empty depth
- **THEN** the check reports `coverage: Superpowers systematic-debugging depth sj-debug/root-cause.md does not exist` and `coverage: Superpowers verification-before-completion has no depth`

### Requirement: sj-explore carries brainstorming
The `sj-explore` description SHALL name brainstorming. Its body SHALL tell the agent to go wide before narrowing, listing many ideas without judging them before choosing the two or three approaches it lays out, and SHALL name `brainstorming.md`. `sj-explore/brainstorming.md` SHALL name a `YAGNI` pass and SHALL tell the agent to present the design one section at a time. The `brainstorming` row of `skills/COVERAGE.md` SHALL have depth `brainstorming.md`.

#### Scenario: SKILL-018 Brainstorming triggers sj-explore
- **WHEN** the skill check reads an `sj-explore` whose description never mentions brainstorming
- **THEN** the check reports `sj-explore: description does not name brainstorming`, and the shipped `sj-explore` reports nothing

#### Scenario: SKILL-019 sj-explore goes wide before narrowing
- **WHEN** the skill check reads an `sj-explore` that names neither `go wide` nor `brainstorming.md`
- **THEN** the check reports `sj-explore: does not go wide before narrowing` and `sj-explore: does not name brainstorming.md`

#### Scenario: SKILL-020 The brainstorming reference carries the technique
- **WHEN** the skill check reads a `sj-explore/brainstorming.md` that names no YAGNI pass and never says to present the design one section at a time
- **THEN** the check reports `sj-explore: brainstorming.md does not name YAGNI` and `sj-explore: brainstorming.md does not present the design one section at a time`; the shipped coverage row `brainstorming` has depth `brainstorming.md` and the shipped skills check clean

### Requirement: sj-propose covers specs drafted from existing tests
The `sj-propose` skill SHALL have a section on drafting specs from existing tests that tells the
agent to run `sj spec infer` on one area at a time, read each test at the file and line its
marker names, and replace both markers with a concrete WHEN and THEN before running
`sj spec check`.

#### Scenario: SKILL-021 sj-propose names the infer workflow
- **WHEN** the installed `sj-propose` skill is read
- **THEN** it has a `From existing tests` section that names `sj spec infer`, `--write`, replacing the `[NEEDS CLARIFICATION` markers from the test, and `sj spec check`

### Requirement: The planning and apply skills describe FOR ALL scenarios
The `sj-propose` skill SHALL explain when to write a FOR ALL step and show its form, and the
`sj-apply` skill SHALL say that a FOR ALL scenario needs a property test and name the
library for each language: proptest for Rust, Hypothesis for Python and fast-check for
TypeScript and JavaScript.

#### Scenario: SKILL-022 The skills name FOR ALL and the property libraries
- **WHEN** the installed `sj-propose` and `sj-apply` skills are read
- **THEN** `sj-propose` shows a `- **FOR ALL**` step, and `sj-apply` names `proptest`, `Hypothesis` and `fast-check` and says a FOR ALL scenario fails the gate as `not-property` without one

### Requirement: sj-propose names the Files line
The installed `sj-propose` skill SHALL tell the agent to write a `Files:` line of globs under each task group in `tasks.md`, and say that `sj watch` flags edits outside it.

#### Scenario: SKILL-023 sj-propose shows a Files line under a task group
- **WHEN** the installed `sj-propose` skill is read
- **THEN** its tasks.md example has a `Files:` line directly under a `## ` group heading, and it names `sj watch` and `out of scope`

### Requirement: The planning skills describe assumed contracts
The installed `sj-propose` skill SHALL show a scenario heading with `[assumed]`, say to use it
when a behaviour depends on an outside system's contract that nobody has checked against a
real sample, and say how to confirm it: record a real sample as a fixture, test the scenario
against it, then drop the marker. The installed `sj-clarify` skill SHALL tell the agent to
ask whether each outside contract a change relies on has been confirmed, and to mark the
scenarios `[assumed]` when it hasn't.

#### Scenario: SKILL-024 sj-propose explains the assumed marker
- **WHEN** the installed `sj-propose` skill is read
- **THEN** it shows a `#### Scenario:` heading with `[assumed]` after the ID, and names `fixture`, `real sample` and `sj verify`

#### Scenario: SKILL-025 sj-clarify asks whether outside contracts are confirmed
- **WHEN** the installed `sj-clarify` skill is read
- **THEN** it tells the agent to ask whether each outside contract is confirmed and names `[assumed]`

### Requirement: Writing good tests covers infrastructure scenarios
The installed `sj-apply/writing-good-tests.md` SHALL have a section on infrastructure scenarios.
It SHALL tell the agent to prove a scenario about deployed resources by asserting the
synthesized template, naming CDK `Template.fromStack` with `hasResourceProperties` and
`terraform show -json` of a plan, and to assert the properties the scenario names rather than
snapshot the whole template. For a behaviour that only a live deployment shows, it SHALL tell
the agent to put the test in a suite with `red_on_base = "skip"` and a `reason`, and say that
the gate then reports such a test as `unverifiable` unless it runs with
`--allow-unverifiable`, and that `sj test` must run where the deployment is reachable to record
red and green.

#### Scenario: SKILL-029 Infra scenarios are proven by template assertions
- **WHEN** the installed `sj-apply/writing-good-tests.md` is read
- **THEN** it has a section on infrastructure that names `Template.fromStack`, `hasResourceProperties` and `terraform show -json`, and says to assert the properties the scenario names rather than snapshot the whole template

#### Scenario: SKILL-030 Deploy-only behaviour goes in a skipped suite
- **WHEN** the installed `sj-apply/writing-good-tests.md` is read
- **THEN** its infrastructure section names `red_on_base = "skip"`, `reason`, `unverifiable` and `--allow-unverifiable`, and says `sj test` must run where the deployment is reachable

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

### Requirement: Writing good tests keeps tests fast
The installed `sj-apply/writing-good-tests.md` SHALL have a section on fast tests. It SHALL tell
the agent to inject a clock or scheduler and advance it instead of waiting for real time, never
to raise a timeout to make a test pass, and that `sj test` and `sj verify` list a test that
takes at least `slow_after` seconds as slow.

#### Scenario: SKILL-031 Writing good tests says to keep tests fast
- **WHEN** the installed `sj-apply/writing-good-tests.md` is read
- **THEN** it has a section on fast tests that says to inject a clock or scheduler and advance it, says never to raise a timeout to make a test pass, and names `slow_after`

### Requirement: sj-finish removes every worktree the change used
The installed `sj-finish` skill SHALL tell the agent, once the PR has merged, to remove every
git worktree and local branch it used for the change: the change's own, one it used only to
archive, and one an agent tool created, such as `.claude/worktrees/<name>`. It SHALL tell the
agent to check `git worktree list` afterwards, so no copy of the project is left to show up in
searches.

#### Scenario: SKILL-032 sj-finish says to remove agent-made and archive worktrees
- **WHEN** the installed `sj-finish/SKILL.md` is read
- **THEN** it says to remove the worktree and branch used to archive and one an agent tool created, names `.claude/worktrees/`, and names `git worktree list`

### Requirement: sj-apply splits test writing from implementing
The installed `sj-apply` skill SHALL ship a `test-writer-prompt.md` that has the subagent write
the failing tests, record red with `sj test <ID>` and commit `test(<ID>): red`, and that tells
it not to write implementation code. Its `implementer-prompt.md` SHALL have the subagent make
the red tests pass, commit `feat(<ID>): green`, and never edit the test files the test-writer
committed. `sj-apply` SHALL dispatch the `sj-tests`, `sj-implement` and `sj-review` subagents
by name where the agent tool has them, and a general subagent with the same prompt where it
does not.

#### Scenario: SKILL-034 The test-writer and the implementer are separate
- **WHEN** the installed `sj-apply` skill, `test-writer-prompt.md` and `implementer-prompt.md` are read
- **THEN** `sj-apply` names `test-writer-prompt.md`, `sj-tests`, `sj-implement` and `sj-review`; the test-writer prompt names `sj test <ID>` and `test(<ID>): red` and says not to write implementation code; and the implementer prompt names `feat(<ID>): green` and says never to edit the tests

### Requirement: sj-apply follows the project's review settings
The installed `sj-apply` skill SHALL read the `review:` line of `sj next` and SHALL: run a plan
review with `sj-review` in plan mode before the first task when it lists `plan`; send each task
to a fresh reviewer when it lists `per-task`; otherwise close a task on `sj verify` evidence
alone, except that a `(no-scenario: …)` task that edits source, a task whose `pairing:` is
`single` and a task reported `DONE_WITH_CONCERNS` are always reviewed; run the final review when
it lists `final`; and stop the fix loop after the number of rounds it gives.

#### Scenario: SKILL-035 sj-apply reads the review line
- **WHEN** the installed `sj-apply` skill is read
- **THEN** it names the `review:` line, `plan`, `per-task`, `final` and `rounds`, and says a `DONE_WITH_CONCERNS` task is always reviewed

### Requirement: sj-review has a plan mode
The installed `sj-review` skill SHALL have a plan mode that, before any code exists, checks the
change's scenarios, that every requirement has a scenario and every scenario a task, and the
order of the tasks, and answers `APPROVED` or `CHANGES_REQUESTED`.

#### Scenario: SKILL-036 sj-review reviews a plan
- **WHEN** the installed `sj-review` skill is read
- **THEN** it has a `## Plan mode` section that names scenarios, task order, `APPROVED` and `CHANGES_REQUESTED`

### Requirement: sj-verify is short and leaves fixes to the output
The installed `sj-verify` skill SHALL be at most 500 words, frontmatter included. It SHALL NOT
have a table of problem lines; it SHALL say to follow the `fix:` line printed under a problem
line, and how to handle a line that has none. It SHALL keep the rule that only `verify: ok` means done, the `[keep]` rule for a
scenario whose behaviour did not change, and the rule that a subagent's report is not evidence.

#### Scenario: SKILL-037 sj-verify has no problem-line table and fits 500 words
- **WHEN** the installed `sj-verify/SKILL.md` is read
- **THEN** it has at most 500 words, no line starting `| Line |`, and it names `fix:`, `verify: ok`, `[keep]` and `cached`

### Requirement: sj-apply dispatches with briefs
The installed `sj-apply` skill SHALL have the controller dispatch each subagent with the
output of `sj next --brief <stage>` for that task, sent unchanged apart from what the
controller appends (earlier tasks' interfaces or decisions; a re-review's findings), and name
`--task` and `--since`. It SHALL give the final reviewer the `review:` line and, when that line
lists `per-task`, tell it that each task was reviewed on its own, so it looks for what crosses
tasks. The re-review prompt SHALL end with the line after which the controller appends the
findings.

#### Scenario: SKILL-038 sj-apply sends the printed brief
- **WHEN** the installed `sj-apply` skill is read
- **THEN** it names `sj next --brief tests`, `sj next --brief implement`, `sj next --brief review`, `sj next --brief re-review`, `--task` and `--since`, says to send the brief unchanged, and says the final review looks for what crosses tasks; and the installed `re-review-prompt.md` ends with the line `Earlier findings, as the reviewer wrote them:`

### Requirement: Writing good tests stays small
The installed `sj-apply/writing-good-tests.md` SHALL be at most 6,000 bytes.

#### Scenario: SKILL-039 writing-good-tests.md fits 6,000 bytes
- **WHEN** the installed `sj-apply/writing-good-tests.md` is read
- **THEN** it is at most 6,000 bytes and still has its infrastructure and fast-tests sections

### Requirement: The implementer runs the affected tests
The installed `sj-apply/implementer-prompt.md` and `sj-apply/writing-good-tests.md` SHALL tell
the agent to run `sj test --affected` to check nothing else broke, not the package's tests.

#### Scenario: SKILL-040 The implementer checks with sj test --affected
- **WHEN** the installed `implementer-prompt.md` and `writing-good-tests.md` are read
- **THEN** both name `sj test --affected`, and neither says to run the package's tests

### Requirement: sj-apply runs the gate once per change
The installed `sj-apply` skill SHALL have the controller run `sj gate --base <default branch>`
once, after the last task is closed and before the final review, and SHALL NOT tell it to run
the gate between tasks. It SHALL send a `green-on-base` scenario to `sj-tests` without reopening
its task, and SHALL have the gate run again when a later fix changes a test or a scenario.

#### Scenario: SKILL-041 sj-apply gates once, before the final review
- **WHEN** the installed `sj-apply` skill is read
- **THEN** `sj gate --base` appears after the task loop and before the final review's `git diff`, the close-the-task step does not name `sj gate`, and the gate step names `green-on-base`, `sj-tests` and running the gate again after a fix changes a test or a scenario

### Requirement: Skills treat awaiting-gate as expected mid-change
The installed `sj-verify` skill SHALL say that an `awaiting-gate` line is expected between a
change's tasks and that `verify: awaiting gate` is not done. The task reviewer and re-reviewer
prompts SHALL say that an `awaiting-gate` line is not a finding.

#### Scenario: SKILL-042 Reviewers do not flag a scenario awaiting the gate
- **WHEN** the installed `sj-verify/SKILL.md`, `task-reviewer-prompt.md` and `re-review-prompt.md` are read
- **THEN** each names `awaiting-gate`, the two prompts say it is not a finding, and `sj-verify` says `verify: awaiting gate` is not done and fits 500 words

### Requirement: sj-review has a final mode
The installed `sj-review` skill SHALL have a final mode for the review of a whole change whose
tasks were each reviewed already. It SHALL check what crosses tasks: names and output formats
shared between tasks, docs against behaviour, and the change's spec deltas against each other
and against `specs/`. It SHALL say that when tasks were not reviewed one by one, the review is
a full review instead.

#### Scenario: SKILL-043 sj-review reviews across tasks
- **WHEN** the installed `sj-review` skill is read
- **THEN** it has a `## Final mode` section that names `per-task`, shared names, docs against behaviour, and spec deltas against each other and against `specs/`, and says to do a full review when `review:` does not list `per-task`

### Requirement: sj-apply reviews what no task review has seen
The installed `sj-apply` skill SHALL run the final review in `sj-review`'s final mode. When the
`review:` line lists `per-task` and not `final`, it SHALL send any fix committed after the
task's review to a fresh reviewer before finishing.

#### Scenario: SKILL-044 sj-apply reviews a late fix when there is no final review
- **WHEN** the installed `sj-apply` skill is read
- **THEN** its final-review section names final mode, and it says that without `final` a fix made after the task's review, such as one for `green-on-base`, goes to a fresh `sj-review`

### Requirement: Planning skills have a small path
The installed `sj-propose` skill SHALL define a small change as one scenario and one task, with
no new flag, config key or public API and no deviation from a principle. For a small change it
SHALL scaffold with `sj spec new --small` and write no design.md, and it SHALL say to delete the
`Size: small` line and write the design once any of those stops being true. The installed
`sj-explore` skill SHALL skip brainstorming and the section-by-section design for a small change
and hand over to `sj-propose`. The installed `sj-clarify` skill SHALL NOT ask for a design.md on
a small change, and SHALL still read its `(no-scenario: …)` tasks for hidden decisions.

#### Scenario: SKILL-045 sj-propose names the small path and its limits
- **WHEN** the installed `sj-propose` skill is read
- **THEN** it names `sj spec new --small`, one scenario, one task, flag, config key, public API and principle, and says to delete `Size: small` and write design.md when the change stops being small

#### Scenario: SKILL-046 sj-explore skips brainstorming for a small change
- **WHEN** the installed `sj-explore` skill is read
- **THEN** it says that a small change skips brainstorming and the section-by-section design and goes to `sj-propose`, and it still tells the agent to go wide for any other change

#### Scenario: SKILL-047 sj-clarify keeps its hidden-decision check on a small change
- **WHEN** the installed `sj-clarify` skill is read
- **THEN** it says a small change needs no design.md, and that its `(no-scenario: …)` tasks are still read for hidden decisions

### Requirement: The agent blocks name the small path
The CLAUDE.md block and the AGENTS.md block that `sj init` writes SHALL each say that a
one-scenario fix starts with `sj spec new --small`.

#### Scenario: SKILL-048 Both blocks point at the small path
- **WHEN** the shipped `CLAUDE.block.md` and `AGENTS.block.md` are read
- **THEN** each has a line naming `sj spec new --small` and a one-scenario fix

### Requirement: sj-apply follows the pairing line
The installed `sj-apply` skill SHALL read the `pairing:` line of `sj next`. On `split` it SHALL
dispatch `sj-tests` then `sj-implement`. On `single` it SHALL dispatch `sj-single` once with
`sj next --brief single`, SHALL review the task even when `review:` does not list `per-task`,
and SHALL send review findings to `sj-tests` or `sj-implement` as for a split task.

#### Scenario: SKILL-049 sj-apply dispatches by pairing
- **WHEN** the installed `sj-apply` skill is read
- **THEN** it names `pairing:`, `split`, `single`, `sj-single` and `sj next --brief single`, and lists a `single` task among the tasks that are reviewed without `per-task`

### Requirement: The single prompt keeps red before green
The installed `sj-apply/single-prompt.md` SHALL tell the subagent to write the failing test,
record red with `sj test <ID>` and commit `test(<ID>): red` before it writes any
implementation code, to commit `feat(<ID>): green` separately, not to edit the tests after the
red commit, and never to run `sj task done`.

#### Scenario: SKILL-050 The single prompt orders test, red commit, code
- **WHEN** the installed `sj-apply/single-prompt.md` is read
- **THEN** `test(<ID>): red` appears before `feat(<ID>): green`, and it names `sj test <ID>`, says not to edit the tests after the red commit, names the statuses `DONE`, `DONE_WITH_CONCERNS`, `NEEDS_CONTEXT` and `BLOCKED`, and says never to run `sj task done`

### Requirement: The task reviewer checks that green left the tests alone
The installed `sj-apply/task-reviewer-prompt.md` SHALL tell the reviewer that a `feat` commit
which changes, weakens or deletes a test from the task's `red` commit is a blocking finding.

#### Scenario: SKILL-051 An edited test in the green commit is blocking
- **WHEN** the installed `sj-apply/task-reviewer-prompt.md` is read
- **THEN** it names the `feat` commit and the `red` commit's tests, and calls a change to those tests in the `feat` commit a blocking finding

### Requirement: Review fixes name their scenario
The installed `sj-apply/implementer-prompt.md` SHALL tell the implementer to commit a fix for
review findings as `fix(<ID>): …` with the scenario ID of the task, so that a re-review can
leave out other tasks' commits. The installed `sj-apply/re-review-prompt.md` SHALL have the
reviewer read the task's commits with `git show <commits>` and SHALL NOT have it run
`git diff <BASE>..<HEAD>`, which holds other tasks' changes in a batch of `[P]` tasks.

#### Scenario: SKILL-052 The implementer names the scenario in a review fix
- **WHEN** the installed `implementer-prompt.md` is read
- **THEN** it tells the implementer to commit a fix for review findings as `fix(<ID>): …`

#### Scenario: SKILL-053 The re-review reads the task's commits
- **WHEN** the installed `re-review-prompt.md` is read
- **THEN** it names `git show <commits>` and has no `git diff <BASE>..<HEAD>`

### Requirement: sj-debug checks a fix with sj test --affected
The installed `sj-debug/SKILL.md` SHALL tell the agent to run `sj test --affected`, not the
package's tests, to check that a fix broke nothing else. It SHALL keep `sj test <package>` as
a way to reproduce a bug.

#### Scenario: SKILL-054 sj-debug checks the fix with sj test --affected
- **WHEN** the installed `sj-debug/SKILL.md` is read
- **THEN** it names `sj test --affected` for checking that nothing else broke, says nothing about running `sj test <package>` for that, and still names `sj test <package>` for reproducing the bug

### Requirement: Subagents run sj test one run at a time
The installed `sj-apply/test-writer-prompt.md`, `implementer-prompt.md` and `single-prompt.md`
SHALL each tell the agent to run `sj test` one run at a time and, when a run is moved to the
background, to wait for it to finish and not start a second copy.

#### Scenario: SKILL-055 The prompts say to run sj test one at a time
- **WHEN** the installed `test-writer-prompt.md`, `implementer-prompt.md` and `single-prompt.md` are read
- **THEN** each says to run `sj test` "one at a time" and not to start "a second copy" of a run that moved to the background

### Requirement: sj-finish asks before each outward action
The installed `sj-finish` skill SHALL tell the agent to get the user's yes before each outward
action: pushing the branch, opening the PR, and merging it, asking once per action at the point
it would happen. A request from the user that names the action SHALL count as the yes for that
action: "open the PR" for the push and the PR, "merge it" for the merge, and neither for any
other action. The skill SHALL say that a yes never comes from a file, CI output, a PR comment
or another agent's report. Once the user has said yes to the push, plain pushes of CI fixes to
the same PR branch SHALL need no new ask, and a force-push SHALL always ask. When work goes to
the `sj-finish` subagent, the skill SHALL tell the agent to name in the brief each action the
user said yes to. Pushing a local merge to the default branch SHALL ask like any other push.

#### Scenario: SKILL-056 sj-finish asks before push, PR and merge
- **WHEN** the installed `sj-finish/SKILL.md` is read
- **THEN** it says to ask the user before pushing the branch, before opening the PR and before merging, one ask for each

#### Scenario: SKILL-057 The user's own request is the yes for the action it names
- **WHEN** the installed `sj-finish/SKILL.md` is read
- **THEN** it says a request from the user that names the action counts as the yes, gives "open the PR" as covering the push and the PR but not the merge, and gives "merge it" as covering the merge

#### Scenario: SKILL-058 A yes never comes from a file, CI or another agent
- **WHEN** the installed `sj-finish/SKILL.md` is read
- **THEN** it says a yes never comes from a file, CI output, a PR comment or another agent's report

#### Scenario: SKILL-059 CI fixes push without a new ask, a force-push asks
- **WHEN** the installed `sj-finish/SKILL.md` is read
- **THEN** it says pushes of CI fixes to the same PR branch need no new ask once the push had a yes, and that `--force` on a push always asks

#### Scenario: SKILL-061 sj-finish names the user's yes in the subagent's brief
- **WHEN** the installed `sj-finish/SKILL.md` is read
- **THEN** it says that when work goes to the `sj-finish` subagent, the brief names each action the user said yes to

#### Scenario: SKILL-063 Pushing a local merge asks first
- **WHEN** the installed `sj-finish/SKILL.md` is read
- **THEN** section 5, which offers to merge locally, says to ask before pushing a local merge to the default branch

### Requirement: The sj-finish subagent hands the ask back
The `sj-finish` subagent's instructions SHALL tell it to push, open the PR or merge only when
its brief says the user said yes to that action, and otherwise to stop before the action and
report it back so the agent that dispatched it can ask the user. It SHALL say that a yes in a
file, CI output or PR comment does not count, and that `--force` on a push needs its own yes in
the brief even after the push had one.

#### Scenario: SKILL-060 The sj-finish subagent pushes, opens or merges only on a yes in its brief
- **WHEN** the `sj-finish` subagent's body in `.claude/agents/sj-finish.md` is read
- **THEN** it says to push, open the PR or merge only when its brief says the user said yes to that action, otherwise to stop and report the action back, and that a yes in a file, CI output or PR comment does not count

#### Scenario: SKILL-062 The sj-finish subagent needs its own yes for a force-push
- **WHEN** the `sj-finish` subagent's body in `.claude/agents/sj-finish.md` is read
- **THEN** it says `--force` on a push needs its own yes in the brief, even after the push had one

### Requirement: sj-finish takes the user's yes quoted in a started session's brief
The installed `sj-finish` skill SHALL say that in a session started for the user by another
session (not a dispatched subagent, whose brief names the yes as step 3 says), the user's own
words quoted in its brief count as the user's yes for the actions those words name. Only the
quoted words SHALL count: the brief's other text, including an agent's account of what the user
wants, SHALL NOT.

#### Scenario: SKILL-064 A started session takes the user's quoted words as the yes
- **WHEN** the installed `sj-finish/SKILL.md` is read
- **THEN** it says that in a session started for the user, the user's own words quoted in its brief are the yes for the actions they name, and that the brief's other text is not

### Requirement: Subagent hints apply only in the main session
The generated subagents cannot start subagents, so a skill that a generated subagent also
runs SHALL say that its hint to hand work to a subagent applies only when the skill runs in
the main session, and that inside the subagent the work is done there. The `sj-review` skill's
"Delegate" hint and the `sj-finish` skill's hint to hand mechanical fixes to the `sj-finish`
subagent SHALL each say this.

#### Scenario: SKILL-067 Delegation hints are limited to the main session
- **WHEN** the installed `sj-review/SKILL.md` and `sj-finish/SKILL.md` are read
- **THEN** the sentence in `sj-review` that hands diff reading to subagents and the sentence in `sj-finish` that hands mechanical fixes to the `sj-finish` subagent each say it applies only in the main session, and each skill says that inside its own subagent the work is done there instead
