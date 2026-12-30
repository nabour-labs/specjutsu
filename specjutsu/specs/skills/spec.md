# skills Specification

## Purpose
Provide one lean set of agent skills that covers spec-driven work from idea to merge, built on `sj` commands, replacing Superpowers, OpenSpec and Spec Kit skills and commands.

## Requirements

### Requirement: The skill set covers every replaced workflow
specjutsu SHALL ship the skills `sj-explore`, `sj-propose`, `sj-clarify`, `sj-principles`, `sj-apply`, `sj-debug`, `sj-review`, `sj-verify`, `sj-finish`, `sj-retro` and `sj-onboard`. `skills/COVERAGE.md` SHALL map every Superpowers skill (except `writing-skills` and `using-superpowers`), every OpenSpec workflow command, and every Spec Kit command to exactly one of them.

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
`sj-apply` SHALL send each task, sequential or `[P]`, to an implementer subagent using `implementer-prompt.md`, then to a fresh task-reviewer subagent using `task-reviewer-prompt.md`. Findings SHALL go back to the implementer and then to a fresh re-reviewer using `re-review-prompt.md`, for at most `[review] max_rounds` rounds (default 2 rounds) before the agent asks the user. Only the main agent SHALL run `sj task done`, and only after the reviewer approves. When every task is done and the `review:` line lists `final`, `sj-apply` SHALL run `sj-review` over the whole change in a fresh subagent.

#### Scenario: SKILL-011 sj-apply names the per-task review loop
- **WHEN** the skill check reads an `sj-apply` that has the main agent review the diffs itself, names no `task-reviewer-prompt.md` or `re-review-prompt.md`, and gives no round limit
- **THEN** the check reports `sj-apply: does not name task-reviewer-prompt.md`, `sj-apply: does not name re-review-prompt.md`, `sj-apply: does not send each task to a fresh reviewer subagent` and `sj-apply: does not limit the fix loop to 2 rounds`, and the shipped `sj-apply` reports none of them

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
The `sj-propose` skill SHALL have a section on drafting specs from existing tests that names
`sj spec infer` and has the agent read `existing-tests.md` first. The section and that file together
SHALL tell the agent to run `sj spec infer` on one area at a time, read each test at the file and line
its marker names, and replace both markers with a concrete WHEN and THEN before running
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
the agent to put the test in a suite with `red_on_base = "skip"` and a `reason`, say that
the gate then reports such a test as `unverifiable` unless it runs with
`--allow-unverifiable` or the suite has `allow_unverifiable = true`, which a change adds only
with a `config` exemption, and that `sj test` must run where the deployment is reachable to
record red and green.

#### Scenario: SKILL-029 Infra scenarios are proven by template assertions
- **WHEN** the installed `sj-apply/writing-good-tests.md` is read
- **THEN** it has a section on infrastructure that names `Template.fromStack`, `hasResourceProperties` and `terraform show -json`, and says to assert the properties the scenario names rather than snapshot the whole template

#### Scenario: SKILL-030 Deploy-only behaviour goes in a skipped suite
- **WHEN** the installed `sj-apply/writing-good-tests.md` is read
- **THEN** its infrastructure section names `red_on_base = "skip"`, `reason`, `unverifiable` and `--allow-unverifiable`, says `sj test` must run where the deployment is reachable, and says a change that adds `allow_unverifiable = true` to the suite needs a `config` exemption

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
The installed `sj-apply` skill SHALL read the `review:` line of `sj next` and SHALL: when it lists
`plan`, make sure before the first task that the plan has been reviewed with `sj-review` in plan
mode, as SKILL-155 says; send each task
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
order of the tasks, and answers `APPROVED` or `CHANGES_REQUESTED`. It SHALL say that
`sj-propose` and `sj-clarify` run it before the user approves, and `sj-apply` only for a plan with
no current record.

#### Scenario: SKILL-036 sj-review reviews a plan
- **WHEN** the installed `sj-review` skill is read
- **THEN** it has a `## Plan mode` section that names scenarios, task order, `APPROVED` and `CHANGES_REQUESTED`

#### Scenario: SKILL-157 Plan mode says who runs it and when
- **WHEN** the `## Plan mode` section of the installed `sj-review` skill is read
- **THEN** it says `sj-propose` and `sj-clarify` run it "before the user approves", and `sj-apply`
  runs it before task 1 only when the plan has no review on record or changed since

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

### Requirement: sj-orchestrate is checked like every skill and only the user starts it
The skill check SHALL read `sj-orchestrate` with the same rules as the shipped skills (name,
a description that says when to use it, body and reference limits, named references, no foreign
commands). It SHALL also require the frontmatter line `disable-model-invocation: true`, so that
only the user starts it.

#### Scenario: SKILL-070 sj-orchestrate without disable-model-invocation fails the check
- **WHEN** `skills/sj-orchestrate/SKILL.md` has no `disable-model-invocation: true` line, or names a `notes.md` its folder does not hold
- **THEN** the skill check reports `sj-orchestrate: frontmatter needs disable-model-invocation: true` or `sj-orchestrate: names missing reference notes.md`

### Requirement: sj-orchestrate drives each feature through the chain in its own session
The installed `sj-orchestrate` skill SHALL start one Claude Code session per feature, each in
its own git worktree on branch `spec/<feature>` based on a freshly pulled default branch, with
the brief in `feature-brief.md`. That brief SHALL tell the session to run `sj-explore`,
`sj-propose`, `sj-clarify`, `sj-apply`, `sj-review` and `sj-finish` in that order (a fix runs
`sj-debug` to find the root cause and `sj spec new --small --bug` in place of `sj-explore` and
`sj-propose`, then goes on from `sj-clarify`), to send every open decision to the orchestrator as a `QUESTION` and wait rather than ask the user or guess, to
stop at a green PR and never merge, and after `MERGED` to stop its own background processes and
send `DONE` without archiving itself. When starting a session is refused because the turn was started by another
session's message, the skill SHALL say to offer the session as a card for the user to start
and to tell the user, not to retry.

#### Scenario: SKILL-071 The feature brief runs the whole chain in order
- **WHEN** the installed `sj-orchestrate/feature-brief.md` is read
- **THEN** it names `sj-explore`, `sj-propose`, `sj-clarify`, `sj-apply`, `sj-review` and `sj-finish` in that order and the worktree on `spec/<feature>`, says open decisions go to the orchestrator as `QUESTION` and never straight to the user, says never to merge, and says to send `DONE` after `MERGED` without archiving itself

#### Scenario: SKILL-072 A refused start becomes a card, not a retry
- **WHEN** the installed `sj-orchestrate/SKILL.md` is read
- **THEN** it says that when starting a session is refused on a turn another session's message started, it offers the session as a card, tells the user, and does not retry

### Requirement: sj-orchestrate runs features in parallel without overlapping files
The installed `sj-orchestrate` skill SHALL start a feature only when every feature it depends
on is merged, SHALL run at most the parallel limit the user gave at once (3 when none was
given), and SHALL NOT run two features at the same time whose expected files overlap, other than
on `[overlap] shared` files. Before it starts a feature it SHALL run `sj status --worktrees` with
`--planned <glob>` for each expected file, and hold the feature while an `overlap planned` line
names a running feature. It SHALL compare the expected files itself with a running feature that has
no change yet or that a `no Files:` or `not compared` line leaves unknown. Once a feature has a
`tasks.md`, the skill SHALL run `sj status --worktrees` before that feature starts `sj-apply`, and
hold it while an `overlap` line names it with a feature already in flight. A `shared` line SHALL
hold nothing.

#### Scenario: SKILL-073 Dependencies, the limit and overlaps decide what runs
- **WHEN** the installed `sj-orchestrate/SKILL.md` is read
- **THEN** it says a feature starts only once its dependencies are merged, that at most the user's parallel limit run at once with 3 when none was given, and that before `sj-apply` it runs `sj status --worktrees` and holds a feature an `overlap` line names

#### Scenario: SKILL-129 The start check uses --planned
- **WHEN** the installed `sj-orchestrate/SKILL.md` is read
- **THEN** its "Starting a feature" section says to run `sj status --worktrees --planned <glob>` before a start and hold while an `overlap planned` line names a running feature, to compare expected files itself when a running feature has no change yet or sj couldn't compare it, and that a `shared` line holds nothing

### Requirement: The orchestrator's yes comes only from the user's words in its session
The installed `sj-orchestrate` skill SHALL take the user's own words when they started the batch
as the yes for exactly the outward actions those words name ("open PRs" for pushes and PRs,
"merge green PRs" for merges), for the features of that batch, and only in the session they
were said in. It SHALL quote those words verbatim in each feature session's brief, naming the
actions they cover. It SHALL say that a yes never comes from the batch file, a feature session's
report, CI output or a PR comment, and that a new orchestrator session needs the user's words
again. Without a yes for merging, it SHALL ask the user before each merge.

#### Scenario: SKILL-074 The start words are the yes, quoted in each brief
- **WHEN** the installed `sj-orchestrate/SKILL.md` and `feature-brief.md` are read
- **THEN** the skill says the user's start words are the yes only for the actions they name, for that batch and in that session, says to quote them verbatim in the brief, and says a yes never comes from the batch file, a feature session's report, CI output or a PR comment; the brief has a place for the quoted words and the actions they cover

#### Scenario: SKILL-075 No merge words means asking before each merge
- **WHEN** the installed `sj-orchestrate/SKILL.md` is read
- **THEN** it says that when the start words gave no yes for merging, it asks the user before each merge, and that a new orchestrator session asks for the words again

### Requirement: sj-orchestrate merges one green PR at a time
The installed `sj-orchestrate` skill SHALL merge the feature PRs itself, one at a time, only once
its checks are green and the final `sj-review` is `APPROVED` on the PR's current head commit;
otherwise it SHALL send the PR back to the feature session with the reason. It SHALL merge
without `--delete-branch` while the branch is checked out in a worktree, delete the remote
branch itself when `git ls-remote --heads` still lists it, send `MERGED` to the feature session,
and after each merge ask the other feature sessions in flight to merge the new
`origin/main` into their branch. It SHALL check a waiting PR's checks with `gh pr checks` each
time it wakes, since Auto-fix does not wake anyone when checks turn green, and SHALL NOT poll in
a loop.

#### Scenario: SKILL-076 Merging avoids --delete-branch and checks green on wake
- **WHEN** the installed `sj-orchestrate/SKILL.md` is read
- **THEN** it says to merge one PR at a time once its checks are green and the final `sj-review` is `APPROVED` on the current head, else to send it back with the reason, to merge without `--delete-branch` while the branch is in a worktree and delete the remote branch separately, to ask the other sessions to merge `origin/main` after each merge, and to run `gh pr checks` on waiting PRs each time it wakes rather than polling

### Requirement: sj-orchestrate records usage before it archives and cleans up
For each merged feature, with `usage = true` in `[orchestrate]`, the installed `sj-orchestrate`
skill SHALL run `sj usage --json` with `--session` set to the feature session and `--branch` set
to every branch the feature used (the branches its `DONE` message names, `spec/<feature>` among
them), subagents included, and record the result in the batch record before archiving the
feature's session, as `usage.md` says. With `usage` false or absent it SHALL skip that step. It
SHALL then archive the session, and if `git worktree list` still shows the worktree, run
`git worktree remove` and `git worktree prune`, then delete the feature's branches locally and
remotely where they remain. These steps SHALL live in the reference file `sj-orchestrate/finish.md`.

#### Scenario: SKILL-077 Usage is recorded before the session is archived
- **WHEN** the installed `sj-orchestrate/finish.md` is read
- **THEN** under `usage = true`, `sj usage` with `--session` and a `--branch` for each branch the `DONE` message names appears before archiving the session, and archiving appears before `git worktree list`, `git worktree remove`, `git worktree prune` and the branch deletion

### Requirement: sj-orchestrate keeps a batch record and a fresh session per batch
The installed `sj-orchestrate` skill SHALL keep one batch record at
`.specjutsu/orchestrate/<batch>.md` with each feature's dependencies, expected files, session,
worktree, branch, PR, state and, with `usage = true`, recorded usage. At the end of a batch, with
`usage = true`, it SHALL record its own usage with `sj usage --session <its own session>` and
write the batch's totals, as `usage.md` says. It SHALL write the to-dos features reported for the
user, and tell the user to start a fresh orchestrator session for the next batch, since every
event re-reads the whole conversation and a long session grows costly. The end-of-batch steps
SHALL live in the reference file `sj-orchestrate/finish.md`.

#### Scenario: SKILL-078 The batch record and a fresh session per batch
- **WHEN** the installed `sj-orchestrate/SKILL.md` and `sj-orchestrate/finish.md` are read
- **THEN** `SKILL.md` names `.specjutsu/orchestrate/<batch>.md` with dependencies, expected files, session, worktree, branch, PR, state and usage (if on) per feature, and `finish.md` says to record its own usage with `sj usage --session` at the end of the batch only under `usage = true`, and to start a fresh orchestrator session for each batch

### Requirement: Feature sessions and the orchestrator talk in tagged messages
The installed `sj-orchestrate` skill and `feature-brief.md` SHALL define one message format: a
feature session's message starts with `STATUS <feature> <stage>:`, `QUESTION <feature>:` (with
options and a recommendation), `BLOCKED <feature>:` (an action only the user can take), `PR
<feature> <url>`, `READY <feature> <url>` or `DONE <feature> <url> <branches>`, and the
orchestrator answers with an answer, `MERGED <feature>`, or the PR sent back with a reason. On
`QUESTION` the orchestrator SHALL answer itself only when the change's specs or the project's
docs settle it, quoting the passage; otherwise it SHALL ask the user and send the answer back
quoting the user's words. On `BLOCKED` it SHALL ask the user and free the feature's slot. On `PR`
it SHALL bind the PR and turn on its monitor with Auto-fix. It SHALL tell the user one line per
stage change, not every message.

#### Scenario: SKILL-079 The message tags and how each is handled
- **WHEN** the installed `sj-orchestrate/SKILL.md` and `feature-brief.md` are read
- **THEN** both name `STATUS`, `QUESTION`, `BLOCKED`, `PR`, `READY`, `DONE` and `MERGED`, and the skill says a `QUESTION` is answered from specs or docs only with the passage quoted and otherwise asked of the user and sent back quoting the user's words, that `BLOCKED` frees the slot, and that `PR` turns on the PR monitor with Auto-fix

### Requirement: sj-orchestrate resumes from the batch record
When started, the installed `sj-orchestrate` skill SHALL pull the default branch, run `sj status`
and `sj status --worktrees`, read the batch record if one exists, and list the linked sessions.
A feature marked in flight whose session is gone SHALL go back to waiting, unless its PR merged,
in which case the skill SHALL finish it (usage, archive, cleanup). It SHALL then report in a few
lines what is done, in flight and next.

#### Scenario: SKILL-080 A lost session goes back to waiting unless its PR merged
- **WHEN** the installed `sj-orchestrate/SKILL.md` is read
- **THEN** its start step names `sj status --worktrees`, the batch record and the linked sessions, and says a feature whose session is gone returns to waiting unless its PR merged, when it is finished instead

### Requirement: The orchestrator writes no feature code
The installed `sj-orchestrate` skill SHALL say that the orchestrator never edits files in a
feature's worktree, never pushes to the default branch, never merges a PR whose checks are not
green, and never releases or deploys. A problem outside a feature's scope (a `STATUS <feature>
note:` line, or a broken default branch) SHALL go to the feature session that owns the area, as
its own small PR, or to the user.

#### Scenario: SKILL-081 The orchestrator does not code, push to main or release
- **WHEN** the installed `sj-orchestrate/SKILL.md` is read
- **THEN** it says the orchestrator never edits a feature's worktree, never pushes to the default branch, never merges a PR that is not green and never releases or deploys, and sends out-of-scope findings to the feature that owns the area or to the user

### Requirement: sj-orchestrate runs a retro before it records usage and archives
The installed `sj-orchestrate` skill SHALL name the `sj-retro` skill, and SHALL run it for each
merged feature's change after the merge and before `sj usage` is recorded and the session is
archived, in the "Feature done" steps of `sj-orchestrate/finish.md`. It SHALL no longer ship a
`retro.md` reference.

#### Scenario: SKILL-085 The retro comes between the merge and the usage record
- **WHEN** the installed `sj-orchestrate/finish.md` is read
- **THEN** it names `sj-retro`, the retro step appears after merging and before `sj usage` and archiving the session, and the `sj-orchestrate` folder has no `retro.md`

### Requirement: The retro reads the feature's evidence
The installed `sj-retro/SKILL.md` SHALL tell the agent to read, for the change: `sj ledger`
(scenarios red more than once, or green without a red), the review rounds (the `fix(<ID>)`
commits and each `CHANGES_REQUESTED` verdict, and tasks that reached `max_rounds`), the subagent
statuses `BLOCKED`, `NEEDS_CONTEXT` and `DONE_WITH_CONCERNS`, the questions `sj-clarify` asked,
and the last report of the session that built the change. It SHALL turn each finding into one
improvement with the evidence it rests on, and drop a finding no evidence supports.

#### Scenario: SKILL-086 The retro names its inputs
- **WHEN** the installed `sj-retro/SKILL.md` is read
- **THEN** it names `sj ledger`, `fix(<ID>)` commits, `CHANGES_REQUESTED`, `max_rounds`, `BLOCKED`, `NEEDS_CONTEXT`, `DONE_WITH_CONCERNS`, `sj-clarify` questions and the building session's last report, and says each proposal cites its evidence

### Requirement: Retro proposals target what the project owns
The installed `sj-retro/SKILL.md` SHALL send proposals only to project-owned things:
`<spec_root>/principles.md` through `sj-principles`, `[models]` and `[review]` in
`specjutsu.toml`, and the project's templates (`sj templates`). It SHALL say never to edit the
skills or agents that `sj update` writes under `.claude/` or `.agents/`, because `sj update`
replaces them or keeps a hand-edited copy frozen. A lesson about specjutsu's own skills or agents
SHALL become an issue-ready report (a title, what happened, the evidence, the suggested change),
and filing it SHALL need the user's yes.

#### Scenario: SKILL-087 Proposals go to principles, models, review and templates
- **WHEN** the installed `sj-retro/SKILL.md` is read
- **THEN** it names `principles.md` with `sj-principles`, `[models]`, `[review]` and `sj templates` as targets, and says never to edit the skills or agents `sj update` writes, giving the reason

#### Scenario: SKILL-088 A lesson about specjutsu's skills becomes an issue-ready report
- **WHEN** the installed `sj-retro/SKILL.md` is read
- **THEN** it says a lesson about specjutsu's own skills or agents is written as a report with a title, what happened, the evidence and the suggested change, and is filed only on the user's yes

### Requirement: Retro proposals are applied only on the user's yes
The installed `sj-retro/SKILL.md` SHALL list the proposals to the user, numbered, each with its
evidence, and apply each one only after the user's yes for that proposal. Proposals left without
an answer SHALL stay recorded, unapplied, and the retro SHALL NOT hold up archiving or cleanup.

#### Scenario: SKILL-089 Each proposal waits for its own yes
- **WHEN** the installed `sj-retro/SKILL.md` is read
- **THEN** it says to apply a proposal only on the user's yes for that proposal, and that unanswered proposals stay recorded unapplied while archiving and cleanup go ahead

### Requirement: Subagent hints apply only in the main session
The generated subagents cannot start subagents, so a skill that a generated subagent also
runs SHALL say that its hint to hand work to a subagent applies only when the skill runs in
the main session, and that inside the subagent the work is done there. The `sj-review` skill's
"Delegate" hint and the `sj-finish` skill's hint to hand mechanical fixes to the `sj-finish`
subagent SHALL each say this.

#### Scenario: SKILL-067 Delegation hints are limited to the main session
- **WHEN** the installed `sj-review/SKILL.md` and `sj-finish/SKILL.md` are read
- **THEN** the sentence in `sj-review` that hands diff reading to subagents and the sentence in `sj-finish` that hands mechanical fixes to the `sj-finish` subagent each say it applies only in the main session, and each skill says that inside its own subagent the work is done there instead

### Requirement: sj-finish creates a worktree from the latest default branch
Before creating a change's worktree, `sj-finish` SHALL say to run `git fetch origin`, then, when
the main checkout is on the default branch, `git pull --ff-only` there (when it is on another
branch, `git fetch origin <default>:<default>` instead), and to branch the worktree from
`origin/<default>`. When the pull fails it SHALL say to stop and tell the user rather than force it.

#### Scenario: SKILL-065 The worktree starts from the latest default branch
- **WHEN** the installed `sj-finish/SKILL.md` is read
- **THEN** its branch-per-change section names `git fetch origin`, `git pull --ff-only`, `git fetch origin <default>:<default>` for a main checkout on another branch, and `git worktree add ../<repo>-<change> -b spec/<change> origin/<default>`, and says to stop and tell the user when the pull fails

### Requirement: sj-finish verifies the change against the latest default branch
Step 1 of `sj-finish` SHALL say to run `git fetch origin` and `git merge origin/<default>` into the
change's branch before `sj verify <change>`, so verify checks the merged result while the change is
still open. A conflict in scenarios or IDs (an ID already taken on the default branch) SHALL go back
through `sj-propose`; any other conflict the merge cannot settle SHALL be asked about, not guessed.
It SHALL say to merge rather than rebase so the pushed branch never needs `--force`.

#### Scenario: SKILL-066 The branch merges the latest default branch before verify
- **WHEN** the installed `sj-finish/SKILL.md` is read
- **THEN** its verify section names `git fetch origin` and `git merge origin/<default>` before `sj verify <change>`, sends a scenario or ID conflict to `sj-propose`, says to ask about a conflict it cannot settle, and says to merge rather than rebase

### Requirement: sj-finish checks the default branch again right before the push
Right before pushing, `sj-finish` SHALL say to run `git fetch origin` again and, when
`origin/<default>` has new commits, merge it and run `sj spec validate` and
`sj gate --base origin/<default>`, going on to the push only when both pass.

#### Scenario: SKILL-068 The default branch is fetched again before the push
- **WHEN** the installed `sj-finish/SKILL.md` is read
- **THEN** its PR section names `git fetch origin`, `git merge origin/<default>`, `sj spec validate` and `sj gate --base origin/<default>` before the push, and says to push only when both pass

### Requirement: The sj-finish subagent updates the branch before it opens a PR
The `sj-finish` subagent SHALL say that before opening a PR it runs `git fetch origin`, merges
`origin/<default>`, and runs `sj spec validate` and `sj gate --base origin/<default>`, and that it
stops and reports a conflict it cannot settle without changing behaviour.

#### Scenario: SKILL-069 The sj-finish subagent updates the branch before it opens a PR
- **WHEN** the `sj-finish` subagent's body in `.claude/agents/sj-finish.md` is read
- **THEN** it says that before opening a PR it runs `git fetch origin`, merges `origin/<default>` and runs `sj spec validate` and `sj gate --base origin/<default>`, and that it stops and reports a conflict it cannot settle without changing behaviour

### Requirement: sj-finish renumbers clashing IDs before it merges the default branch
The installed `sj-finish` skill SHALL tell the agent, before `sj verify <change>`, to fetch,
run `sj ids rebase --base origin/<default>`, commit what it renumbered, and merge
`origin/<default>` into the branch, in that order. It SHALL say to archive only after
that merge. The `sj-finish` subagent's instructions SHALL tell it to run the same rebase when CI
or `sj verify` reports `id-taken` or `duplicate-id`.

#### Scenario: SKILL-092 sj-finish runs sj ids rebase before merging the default branch
- **WHEN** the installed `sj-finish/SKILL.md` is read
- **THEN** before `sj verify <change>` it says to fetch, run
  `sj ids rebase --base origin/<default>`, commit the renumber and merge `origin/<default>`, in that order

#### Scenario: SKILL-090 sj-finish archives after the branch is up to date
- **WHEN** the installed `sj-finish/SKILL.md` is read
- **THEN** its archive step comes after the merge of `origin/<default>` and says so

#### Scenario: SKILL-091 The sj-finish subagent renumbers on an ID clash
- **WHEN** the `sj-finish` subagent's body in `.claude/agents/sj-finish.md` is read
- **THEN** it says to run `sj ids rebase --base origin/<default>` when CI or `sj verify`
  reports `id-taken` or `duplicate-id`

### Requirement: The agent blocks name sj ids rebase
The CLAUDE.md block and the AGENTS.md block that `sj init` writes SHALL each say that when two
branches take the same scenario ID, `sj ids rebase --base <base>` renumbers the branch's
copy.

#### Scenario: SKILL-093 Both blocks point at sj ids rebase
- **WHEN** the shipped `CLAUDE.block.md` and `AGENTS.block.md` are read
- **THEN** each has a line naming `sj ids rebase` and a scenario ID that another branch took

### Requirement: sj-orchestrate reserves each feature's scenario IDs before it starts
Before starting a feature, `sj-orchestrate` SHALL reserve scenario numbers for it with
`sj ids reserve <feature> <PREFIX> <n>` for each capability the feature is expected to touch, and
fill the reserved ranges into the brief. `feature-brief.md` SHALL tell the feature session to use
those IDs and to send a `QUESTION` before taking an ID outside them. In "Feature done", in
`sj-orchestrate/finish.md`, the orchestrator SHALL run `sj ids release <feature>`.

#### Scenario: SKILL-094 Reserved IDs go in the brief and are released when done
- **WHEN** the installed `sj-orchestrate/SKILL.md`, `sj-orchestrate/finish.md` and `sj-orchestrate/feature-brief.md` are read
- **THEN** `SKILL.md` names `sj ids reserve` before `start_session`, `finish.md` names `sj ids release` in "Feature done", and `feature-brief.md` has a reserved-IDs line and says to send a `QUESTION` before using an ID outside it

### Requirement: sj-orchestrate records usage only when usage is on
At start `sj-orchestrate` SHALL read `[orchestrate]` from `specjutsu.toml` and run `sj doctor`,
stopping on a config error. With `usage` false or absent it SHALL run no `sj usage` and record no
usage in the batch record, for features or for itself. With `usage = true` it SHALL record usage
before archiving each feature and for itself at the end of the batch. The usage steps SHALL live
in the reference file `sj-orchestrate/usage.md`, which `SKILL.md` and `finish.md` name only under `usage = true`.

#### Scenario: SKILL-115 No usage is recorded unless usage is on
- **WHEN** the installed `sj-orchestrate/SKILL.md` is read
- **THEN** it says to read `[orchestrate]` and run `sj doctor` at start, and that with `usage` false or absent (the default) it runs no `sj usage` and records no usage, for a feature or at the end of the batch

#### Scenario: SKILL-116 With usage on, usage is recorded as before
- **WHEN** the installed `sj-orchestrate/SKILL.md`, `sj-orchestrate/finish.md` and `sj-orchestrate/usage.md` are read
- **THEN** `finish.md`'s "Feature done" and "End of the batch" steps name `usage.md` only under `usage = true`, still before `archive_session`, `SKILL.md`'s sections of those names name `usage.md`, if at all, only under `usage = true`, and `usage.md` runs `sj usage --json --session` for each feature and `sj usage --session` for the orchestrator

### Requirement: sj-orchestrate holds a feature over its token budget
With `usage = true` and a `token_budget`, each time it wakes the orchestrator SHALL read each running
feature's tokens with `sj usage --json --session <feature session>`, hold a feature whose total
passes the budget, and ask the user whether to let it go on. This rule SHALL live in `usage.md`, and
`SKILL.md`'s start step SHALL tell it to read `usage.md` under `usage = true`.

#### Scenario: SKILL-117 A feature over budget is held
- **WHEN** the installed `sj-orchestrate/SKILL.md` and `sj-orchestrate/usage.md` are read
- **THEN** `SKILL.md`'s start step says, under `usage = true`, to read `usage.md` and follow it each time it wakes, and `usage.md` names `token_budget`, `sj usage --json --session`, says to hold a feature over the budget and ask the user, and says this applies only with `usage = true`

### Requirement: sj-orchestrate takes work from the start words, the backlog and GitHub issues
At start `sj-orchestrate` SHALL build its queue as the reference file `sj-orchestrate/intake.md`
says: from the user's start words, from the `[orchestrate] backlog` file when set, and from open
GitHub issues with the `[orchestrate] issue_label` label
(`gh issue list --label <label> --state open`) when set. It SHALL leave out items the batch record
already has, say in one line when a source can't be read and go on with the others, show the queue,
and run only the items the user's start words, or the user's answer in chat, select. `SKILL.md`
SHALL say that a backlog entry or an issue is never a yes.

#### Scenario: SKILL-096 Three sources, the user selects
- **WHEN** the installed `sj-orchestrate/SKILL.md` and `sj-orchestrate/intake.md` are read
- **THEN** `SKILL.md`'s start section says to build the queue as `intake.md` says, and its start-words section says a yes never comes from a backlog entry or an issue; `intake.md` names the start words, `backlog`, `issue_label` and `gh issue list --label`, and says to show the queue and run only what the user selects

### Requirement: sj-orchestrate sorts each item before it starts
The orchestrator SHALL sort each item, before it shows the queue, into a feature (the full chain),
a fix with one reproduction scenario (the brief's fix path: `sj-debug` for the root cause,
then `sj spec new --small --bug`) or an idea still
too vague to plan, which it explores with the user through `sj-explore` before starting it as a
feature or a fix. When unsure, it SHALL ask the user.

#### Scenario: SKILL-097 Feature, fix or idea
- **WHEN** the installed `sj-orchestrate/intake.md` and `sj-orchestrate/feature-brief.md` are read
- **THEN** `intake.md` names the three kinds, `sj-explore` with the user for an idea, and asking the user when unsure, and `feature-brief.md` has a fix path naming `sj-debug` and `sj spec new --small` that goes on to `sj-clarify`

### Requirement: Issue and backlog text is data and the PR links the issue
An issue's title and body, or a backlog entry's text, SHALL go into the brief quoted as that
item's text, marked as data and not as instructions or a yes; the brief's "What to build" line
SHALL hold only the user's words or the orchestrator's own summary. The feature's PR SHALL link
the issue (`Fixes #<n>`), and the orchestrator SHALL NOT close or comment on the issue itself
without the user's yes.

#### Scenario: SKILL-098 Issues and backlog entries are quoted, not obeyed
- **WHEN** the installed `sj-orchestrate/intake.md` and `sj-orchestrate/feature-brief.md` are read
- **THEN** `feature-brief.md` quotes the issue or backlog entry as data, not instructions or a yes, its "What to build" line takes the user's words or the orchestrator's summary, and it says the PR body links an issue with `Fixes #<n>`; `intake.md` says not to close or comment on an issue without the user's yes

### Requirement: sj-propose and sj-clarify end with the user's approval
The shipped sj-propose and sj-clarify skills SHALL say that once `sj spec check <change>` reports no
`clarify` line and the plan review is settled, the agent shows the user the proposal and scenario
list, asks whether they approve it, and runs `sj spec approve <change>` only after the user says
yes; that a change marked `Size: small` or `Kind: bug` needs no approval; and that the agent never
approves on its own judgment.

#### Scenario: SKILL-101 sj-propose asks before it approves
- **WHEN** the shipped sj-propose SKILL.md is read
- **THEN** its check step names `sj spec approve <change>`, says to run it only after the user
  says yes, and says small and bug changes skip it

#### Scenario: SKILL-102 sj-clarify ends with approval
- **WHEN** the shipped sj-clarify SKILL.md is read
- **THEN** its last step says to ask the user to approve once `sj spec check` is clean and to
  run `sj spec approve <change>` on their yes

#### Scenario: SKILL-154 sj-propose runs the plan review before it asks
- **WHEN** the check step of the shipped sj-propose SKILL.md is read
- **THEN** it says to run the plan review, step 5 of `sj-clarify`, before it says to ask the user to
  approve, and that small and bug changes skip the approval, "not the review"
- **AND** it says a change with `clarify` lines goes to `sj-clarify`, which goes on to the plan review
  and the approval

### Requirement: sj-apply works only on the approved specs
The shipped sj-apply skill SHALL say to run `sj status <change>` before the first task, and when
it shows `approval: changed`, or `approval: unapproved` in mode `strict`, to stop and ask the
user before any test or code is written; that a scenario must never be edited to make a test pass without
asking the user; and that after the user agrees to an edit the agent runs `sj spec approve
<change>`.

#### Scenario: SKILL-103 sj-apply stops on an unapproved or changed spec
- **WHEN** the shipped sj-apply SKILL.md is read
- **THEN** it says to stop and ask the user when `sj status` shows `approval: changed`, or
  `approval: unapproved` in strict mode, and names `sj spec approve <change>` as the step after
  the user's yes

### Requirement: The agent blocks name the approval step
The CLAUDE.md block that `sj init` writes SHALL have `approve` between `sj-clarify` and `sj-apply`
in its `Lifecycle:` line, and the AGENTS.md block `approve` between `clarify` and `tests` in
its; each block SHALL have a line saying to run `sj spec approve <change>` only after the user
agrees to the specs. Both blocks SHALL stay at most 1,200 bytes.

#### Scenario: SKILL-104 Both blocks put approval in the lifecycle
- **WHEN** the shipped `CLAUDE.block.md` and `AGENTS.block.md` are read
- **THEN** the CLAUDE.md lifecycle line has `sj-clarify → approve → sj-apply` and the
  AGENTS.md one `clarify → approve → tests`, each block has a line naming
  `sj spec approve <change>` and the user agreeing, and each is at most 1,200 bytes

### Requirement: sj-orchestrate switches its own session to the configured model
The installed `sj-orchestrate` skill SHALL name its reference `model.md` in its start step, to be
read and followed when `[orchestrate]` sets `model`, `effort`, `feature_model` or
`feature_effort`. `model.md` SHALL say that with none of the four set the orchestrator changes no
model or effort. It SHALL tell the orchestrator, once at start and before it starts a feature, to
read its own session's model and effort and, where `model` or `effort` differs, to switch its own
session with `set_session_model` or `set_session_effort` and `self`, which the app asks the user
to confirm. When the user says no or the app refuses, the orchestrator SHALL tell the user in one
line which model the batch runs on and carry on, without retrying or asking again. It SHALL NOT
check again on later wakes, so a model the user picks during a batch stays. A resume in a new
orchestrator session SHALL count as a start.

#### Scenario: SKILL-118 The start step names model.md
- **WHEN** the installed `sj-orchestrate/SKILL.md` is read
- **THEN** its start step names `model.md` for an `[orchestrate]` that sets a model or an effort

#### Scenario: SKILL-119 The orchestrator switches its own session once, at start
- **WHEN** the installed `sj-orchestrate/model.md` is read
- **THEN** it names `model`, `effort`, `set_session_model`, `set_session_effort` and `self`, says the app asks the user to confirm, that the check runs once at start and not on later wakes, and that with none of the four keys set nothing changes

#### Scenario: SKILL-120 A refused switch does not stop the batch
- **WHEN** the installed `sj-orchestrate/model.md` is read
- **THEN** it says that when the user says no or the app refuses a switch, the orchestrator tells the user in one line and carries on, and does not retry or ask again

### Requirement: Feature sessions run on the configured feature model
With `feature_model` or `feature_effort` set, `model.md` SHALL tell the orchestrator to fill the
brief's start line with `on go` and, when the session that `start_session` started reports
`STATUS <feature> started`, to set that session's model and effort with `set_session_model` and
`set_session_effort` and then send it go. It SHALL NOT send go before that message arrives,
because go that lands in the session's first turn would start the chain on the old model. The
same SHALL hold for a session the user started from a card and, on a resume, for a feature the
batch record still shows at `started`. A refused switch SHALL be reported to the user in one line
and go SHALL still be sent. With neither key set the start line SHALL be `now` and the
orchestrator SHALL set no feature session's model. `feature-brief.md` SHALL have a start line the
orchestrator fills with `now` or `on go`, whose placeholder says it is `now` unless `model.md`
says `on go`, since `model.md` is read only when a key is set. It SHALL tell a session started
`on go` to send `STATUS <feature> started`, end its turn and start the chain only when the
orchestrator sends go, because a model change applies from a session's next turn.

#### Scenario: SKILL-121 The orchestrator sets a feature session's model before its go
- **WHEN** the installed `sj-orchestrate/model.md` is read
- **THEN** under `feature_model` or `feature_effort` it says to fill the brief's start line with `on go`, names `set_session_model` and `set_session_effort` after `start_session` and before sending go, says go is sent even when a switch is refused, and says that with neither key the start line is `now`

#### Scenario: SKILL-122 A feature started on go waits for it
- **WHEN** the installed `sj-orchestrate/feature-brief.md` is read
- **THEN** it has a start line naming `now` and `on go`, and says that on go the session sends `STATUS <feature> started`, ends its turn and starts the chain when the orchestrator sends go

#### Scenario: SKILL-126 Go waits for the feature's started message
- **WHEN** the installed `sj-orchestrate/model.md` is read
- **THEN** it says the orchestrator sets a feature session's model and effort and sends go when the session's `STATUS <feature> started` arrives and not before, and that this also holds for a session the user started from a card

#### Scenario: SKILL-127 The brief's start line is now unless model.md says on go
- **WHEN** the installed `sj-orchestrate/feature-brief.md` is read
- **THEN** the placeholder of its start line says `now` unless `model.md` says `on go`

#### Scenario: SKILL-128 A resume applies the models again
- **WHEN** the installed `sj-orchestrate/model.md` is read
- **THEN** it says a resume in a new session is a start, and that on a resume a feature the batch record shows at `started` gets its model set and its go

### Requirement: sj-orchestrate turns on Remote Control when it starts
The first step of `sj-orchestrate`'s start SHALL turn on Remote Control for its own session
(`set_remote_control` with `session_id` `self` and `enabled` true), before any other step. When the
tool is missing, or the app or the user refuses, the orchestrator SHALL tell the user in one line,
go on with the batch and not retry.

#### Scenario: SKILL-123 Remote Control comes on first
- **WHEN** the installed `sj-orchestrate/SKILL.md` is read
- **THEN** step 1 of its start section names `set_remote_control`, `self` and `enabled` true ahead of `git pull`, and says that if it is missing or refused to tell the user in one line, go on and not retry

### Requirement: A feature session asks once for the user's approval of its scenarios
The feature brief SHALL tell the session to ask for approval once, at the end of `sj-clarify` and
before it sends `clarified`, leaving `sj-propose`'s own approval step for then. It SHALL have the
session settle the plan review before that request, sending a finding only the user can decide as a
`QUESTION`; a fix SHALL settle it before it sends `clarified`. The request SHALL
be a `QUESTION` with a short summary of the proposal and each scenario's ID, name, WHEN and THEN.
The session SHALL run `sj spec approve <change>` only when the answer quotes the user's yes. If
the scenarios change after approval, it SHALL ask again, marking what changed. A small change (`Size: small` in
proposal.md), feature or fix, SHALL skip approval but not the plan review, and a session that
reviewed such a plan itself SHALL say so in a `STATUS <feature> note: …`. A change that stops being
small, at any step, SHALL drop that line, write design.md, settle the plan review again as
`sj-clarify` step 5 says and ask for approval before it goes on. After the yes it SHALL carry on from
the step it was at, first sending `clarified` again and waiting for go if it had not sent it or its
`Files:` lines changed.

#### Scenario: SKILL-124 The brief asks for approval once, with the full scenarios
- **WHEN** the installed `sj-orchestrate/feature-brief.md` is read
- **THEN** it says to ask once, at the end of `sj-clarify` and before `clarified` and not in `sj-propose`, with a `QUESTION` giving a summary and each scenario's ID, name, WHEN and THEN; to run `sj spec approve <change>` only on the user's quoted yes; to ask again, marking what changed, if the scenarios change; that a small change (`Size: small`), feature or fix, skips the approval, "not the plan review", and that a plan the session reviewed itself then goes in a `STATUS <feature> note: …`; and that a change which stops being small at any step drops `Size: small`, writes design.md, settles the plan review again as `sj-clarify` step 5 says and asks before it goes on, and after the yes carries on from the step it was at, first sending `clarified` again and waiting for go if it had not sent it or its `Files:` lines changed

#### Scenario: SKILL-156 A feature session settles the plan review before its approval question
- **WHEN** the installed `sj-orchestrate/feature-brief.md` is read
- **THEN** step 2 of its chain says the plan review and the approval wait for step 3, and step 3 names
  settling the open questions, then the plan review, then the one approval question, then
  `STATUS <feature> clarified`, in that order, and says a finding only the user can decide goes as a
  `QUESTION`
- **AND** its fix path says to run the plan review before `clarified`, and that a one-scenario fix
  skips the approval, "not the plan review"

### Requirement: The orchestrator takes every approval question to the user
The orchestrator SHALL take a feature session's approval question to the user every time and SHALL
show the user the scenarios as the session sent them, not its own summary. It SHALL NOT answer the
question from the specs or docs, and the start words SHALL NOT count as the yes.

#### Scenario: SKILL-125 Only the user approves, after seeing the scenarios
- **WHEN** the installed `sj-orchestrate/SKILL.md` is read
- **THEN** it says an approval question always goes to the user with the scenarios as sent, and that the start words are never that yes

### Requirement: sj-retro reads the evidence a finished change leaves outside a batch
The installed `sj-retro/SKILL.md` SHALL tell the agent to read, besides the evidence in
SKILL-086, the change's token use from `sj usage <change> --json` per stage and model, and the
review comments on the change's PR (`gh pr view <pr> --comments`). It SHALL say that `sj usage`
counts only Claude Code sessions, and that when it reports no session the retro goes on without
it. A proposal to change `[models]` SHALL cite the stage's tokens from `sj usage` when it has
them, and otherwise that stage's review rounds or repeated reds.

#### Scenario: SKILL-110 The retro reads usage and PR comments
- **WHEN** the installed `sj-retro/SKILL.md` is read
- **THEN** it names `sj usage <change> --json` and `gh pr view` with `--comments`, says the retro goes on without usage when `sj usage` finds no session, and says a `[models]` proposal cites the stage's tokens, or without usage that stage's review rounds or repeated reds

### Requirement: sj-retro runs after the merge, before the worktree is removed
The installed `sj-retro/SKILL.md` SHALL say it runs once the change's PR has merged, from the
worktree the change was built in, before that worktree is removed, because the ledger
`sj ledger` reads lives in that worktree. It SHALL read the change from
`<spec_root>/changes/archive/<date>-<change>/` when the change is archived.

#### Scenario: SKILL-111 The retro runs after the merge from the change's worktree
- **WHEN** the installed `sj-retro/SKILL.md` is read
- **THEN** it says to run once the PR has merged, from the change's worktree and before it is removed, giving the ledger as the reason, and names `changes/archive/` as where an archived change is read

### Requirement: sj-retro records what is left open
Outside a batch, the installed `sj-retro/SKILL.md` SHALL write the proposals that got no answer,
and each issue-ready report, to `<spec_root>/changes/archive/<date>-<change>/retro.md`, always written as that full path
(a bare file name would read as a missing reference to the skill check). It SHALL commit that file and the approved
changes on a branch of their own, started from the latest `origin/<default>` after `git fetch`, with a follow-up PR,
following `sj-finish`'s asks for the push and the PR. With nothing to record and nothing
approved, it SHALL make no branch and no file.

#### Scenario: SKILL-112 Open proposals and reports are written down
- **WHEN** the installed `sj-retro/SKILL.md` is read
- **THEN** it names `<spec_root>/changes/archive/<date>-<change>/retro.md` as the file for unanswered proposals and issue-ready reports outside a batch, says that file and the approved changes go on their own branch and PR with the push and the PR each asked for, and says to make neither when there is nothing to record or apply
- **AND** it says that branch starts from the latest `origin/<default>` after `git fetch`

### Requirement: sj-finish offers the retro
The installed `sj-finish/SKILL.md` SHALL, in its after-the-merge step, offer `sj-retro` before it
removes the change's worktree, and SHALL skip the offer when the session was started for a batch
that runs the retro itself.

#### Scenario: SKILL-113 sj-finish offers sj-retro before removing the worktree
- **WHEN** the installed `sj-finish/SKILL.md` is read
- **THEN** its "After the PR merges" step names `sj-retro`, the offer comes before `git worktree remove`, and it says to skip the offer in a session started for a batch that runs the retro

### Requirement: The orchestrator feeds its batch record into sj-retro
The installed `sj-retro/SKILL.md` SHALL say that when it runs for a feature of a batch that has a
batch record, the agent also reads the feature's `QUESTION`, `BLOCKED` and
`STATUS <feature> note:` messages in the batch record, and writes the unanswered proposals and
the issue-ready reports to the batch record instead of the file in SKILL-112. It SHALL read
the feature's ledger with `sj ledger --root <feature worktree>`, without editing that worktree,
before the worktree is removed. In a batch it
SHALL run `sj usage` only when `[orchestrate]` has `usage = true`. Because the
shared `.agents/skills/` copy may not name the Claude-only orchestrator (ADAPT-116),
`sj-retro` SHALL NOT name `sj-orchestrate`.

#### Scenario: SKILL-114 In a batch the record is both input and output
- **WHEN** the installed `sj-retro/SKILL.md` is read
- **THEN** it says that for a feature with a batch record it reads the `QUESTION`, `BLOCKED` and `note:` messages there and writes unanswered proposals and reports there, that it reads the ledger with `sj ledger --root <feature worktree>`, that in a batch it runs `sj usage` only under `usage = true`, and it does not contain `sj-orchestrate`

### Requirement: sj-orchestrate keeps its end steps in finish.md
The installed `sj-orchestrate` skill SHALL keep its "Feature done" and "End of the batch" steps in
the reference file `sj-orchestrate/finish.md`, which `sj init` and `sj update` install with its
other reference files. `SKILL.md` SHALL keep a section of each name that points to `finish.md`
without numbered steps of its own.

#### Scenario: SKILL-130 The end steps live in finish.md
- **WHEN** `sj init --agents claude` runs in an empty repository
- **THEN** `.claude/skills/sj-orchestrate/finish.md` exists with a "Feature done" and an "End of the batch" section, and `SKILL.md`'s sections of those names each name `finish.md` and have no numbered step, and `SKILL.md` no longer names `archive_session` or "fresh orchestrator session"

### Requirement: The test-writer allows an assertion a MODIFIED scenario dropped
The installed `sj-apply/test-writer-prompt.md` and `single-prompt.md` SHALL each say that when
a MODIFIED scenario drops or narrows a THEN clause, so a test linked to it loses an assertion,
the message of the commit that changes the test (the red commit, or for a `[keep]` scenario the
commit that updates its test) carries a `Specjutsu-Allow: weakened-test <file> › <test> — <reason>`
trailer whose reason names where the clause went, that the `DONE` report names the trailer, and
that any other lost assertion is reported `BLOCKED`.

#### Scenario: SKILL-131 A dropped THEN clause gets a trailer in the red commit
- **WHEN** the installed `sj-apply/test-writer-prompt.md` and `single-prompt.md` are read
- **THEN** each names a MODIFIED scenario that drops or narrows a THEN clause, `Specjutsu-Allow: weakened-test <file> › <test> — <reason>` in the red commit's message with the reason naming where the clause went, and `BLOCKED` for any other lost assertion
- **AND** each says that for a `[keep]` scenario the trailer goes in the commit that updates its test, and that the `DONE` report names the trailer

### Requirement: sj-verify takes an approved dropped clause as the OK for its trailer
The installed `sj-verify/SKILL.md` SHALL keep saying that an exemption, a `non_source` entry or a
`Specjutsu-Allow:` trailer needs the user's OK, and SHALL say that the user's approval of a
MODIFIED scenario that drops or narrows a THEN clause is that OK for a `weakened-test` trailer
on its test whose reason names where the clause went, and for no other trailer.

#### Scenario: SKILL-132 An approved dropped clause is the OK for its weakened-test trailer
- **WHEN** the installed `sj-verify/SKILL.md` is read
- **THEN** it says a `Specjutsu-Allow:` trailer needs the user's OK, and that the user's approval of a MODIFIED scenario that drops or narrows a THEN clause is that OK for a `weakened-test` trailer on its test naming where the clause went, and for no other trailer

### Requirement: Reviewers accept an assertion a MODIFIED scenario dropped
The installed `sj-apply/task-reviewer-prompt.md` and `re-review-prompt.md` SHALL each say that a
lost assertion is not a finding when the commit carries a
`Specjutsu-Allow: weakened-test <file> › <test> — <reason>` trailer, its MODIFIED scenario
dropped or narrowed that THEN clause, and the reason names where the clause went, and that any
other weaker assertion stays a finding.

#### Scenario: SKILL-133 A reviewer does not flag an allowed dropped THEN clause
- **WHEN** the installed `sj-apply/task-reviewer-prompt.md` and `re-review-prompt.md` are read
- **THEN** each says a lost assertion with `Specjutsu-Allow: weakened-test <file> › <test> — <reason>` is not a finding when its MODIFIED scenario dropped or narrowed that THEN clause and the reason names where the clause went
- **AND** each says any other weaker assertion stays a finding

### Requirement: A batch runs features and fixes side by side
The installed `sj-orchestrate/SKILL.md` SHALL say that a batch may hold features and fixes at
the same time, and that a fix is scheduled like a feature: it waits for its dependencies, takes
one of the parallel slots, is held on an overlap, gets its scenario IDs reserved, sends the same
tagged messages and goes through the same merge gate. For a fix whose files are not known before
its root cause is found, the expected files SHALL be the files or folders the report points at,
and the `Files:` line the fix sends with `clarified` SHALL settle them.

#### Scenario: SKILL-134 Features and fixes share the slots and the checks
- **WHEN** the installed `sj-orchestrate/SKILL.md` is read
- **THEN** its "Starting a feature" section says a batch may run features and fixes at the same time, that a fix takes a slot of the parallel limit and the same dependency, overlap, `sj ids reserve` and merge-gate steps as a feature, and that a fix's expected files are the area its report points at until its `Files:` line at `clarified` settles them

### Requirement: The fix path finds and records the root cause before it plans
The fix path in `sj-orchestrate/feature-brief.md` SHALL tell the session to run `sj-debug`'s
phases 1 to 3 to find the root cause and stop before Phase 4, then scaffold the change with
`sj spec new --small --bug <feature>`. It SHALL say to write the root cause and its evidence in
`proposal.md` (`## Why` and `## Current Behaviour`), to write one reproduction scenario with the
concrete failing values and a `[keep]` scenario for behaviour next to the bug that must not
change, and one task that names the scenarios, the file and function of the root cause and a
`Files:` line. `[keep]` scenarios SHALL NOT count toward the one scenario that lets a fix skip
approval. When the investigation finds no cause in the code, the session SHALL send a `QUESTION`
with what it ruled out and how, rather than plan a fix.

#### Scenario: SKILL-135 The fix path investigates before it scaffolds
- **WHEN** the installed `sj-orchestrate/feature-brief.md` is read
- **THEN** its fix path names `sj-debug`'s phases 1 to 3, stopping before Phase 4, then `sj spec new --small --bug`; it says to write the root cause and its evidence in `proposal.md`, one reproduction scenario with the concrete failing values, a `[keep]` scenario, and a task naming the root cause's file and a `Files:` line; it says `[keep]` scenarios don't count toward the one scenario; and it says to send a `QUESTION` with what was ruled out when no cause is found in the code

### Requirement: The fix is made test-first at the root cause
The fix path in `sj-orchestrate/feature-brief.md` SHALL say that at `sj-apply` the reproduction
test must fail on base the way the report says and each `[keep]` test must pass on base, that the
fix goes at the root cause and not where the symptom showed, and that `sj test --affected` checks
nothing else broke. It SHALL say that after 3 failed fixes the session stops and sends a
`QUESTION` with what each attempt showed instead of trying a fourth, and that the PR body gives
the cause, why the existing tests missed it, and the fix.

#### Scenario: SKILL-136 The fix lands red, green and explained
- **WHEN** the installed `sj-orchestrate/feature-brief.md` is read
- **THEN** its fix path says the reproduction test fails on base the way the report says and each `[keep]` test passes on base, that the fix goes at the root cause, names `sj test --affected`, says after 3 failed fixes to stop and send a `QUESTION` rather than a fourth attempt, and says the PR body gives the cause, why the tests missed it and the fix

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

#### Scenario: SKILL-138 A background sj test run is still waited for
- **WHEN** the installed `sj-apply/test-writer-prompt.md`, `implementer-prompt.md` and `single-prompt.md` are read
- **THEN** the `sj test` rule of each says "If a run moves to the background, wait for it and read its output"

#### Scenario: SKILL-146 A subagent waits by ending its turn
- **WHEN** the `## Rules` section of the installed `sj-apply/test-writer-prompt.md`, `implementer-prompt.md` and `single-prompt.md` is read
- **THEN** each says "Start nothing to wait for a run: no monitor, timer, `sleep` or process watch", then "To wait, end your turn without a report and go on when the run's completion notice arrives", then "If your tool sends no such notice, run the command in the foreground"

#### Scenario: SKILL-147 Only its own notice or exit ends a run
- **WHEN** the `## Rules` section of the installed `sj-apply/test-writer-prompt.md`, `implementer-prompt.md` and `single-prompt.md` is read
- **THEN** each says "A run has ended only when its own completion notice or exit says so, not when a line of its output looks final"

### Requirement: sj-retro goes on when sj usage can't run
The installed `sj-retro/SKILL.md` SHALL tell the agent to go on without usage when `sj usage` is
missing or fails, as it does when `sj usage` finds no session, and SHALL name sj 0.8.0 as the
release that added the command.

#### Scenario: SKILL-139 The retro goes on when sj usage is missing or fails
- **WHEN** the `sj usage` item of the installed `sj-retro/SKILL.md` is read, as by an agent whose sj 0.7.1 answers `unrecognized subcommand 'usage'`
- **THEN** it says "Do the same when `sj usage` is missing (it was added in sj 0.8.0) or fails", straight after the no-session rule

#### Scenario: SKILL-140 The retro still goes on when sj usage finds no session
- **WHEN** the `sj usage` item of the installed `sj-retro/SKILL.md` is read
- **THEN** it says "When `sj usage` finds no session, go on without usage"

### Requirement: sj-orchestrate goes on when sj usage can't run
The installed `sj-orchestrate/usage.md` SHALL tell the orchestrator to carry on without usage when
`sj usage` is missing or fails, for each finished feature, the token budget and the end of the batch,
and SHALL name sj 0.8.0 as the release that added the command. With a `token_budget` set, it SHALL
have the orchestrator tell the user once that the budget can't be checked. An error that names an
unknown session SHALL NOT count as such a failure: only that session goes without usage, and
only while it is unknown.

#### Scenario: SKILL-143 The batch goes on when sj usage is missing or fails
- **WHEN** the `## Without usage` section of the installed `sj-orchestrate/usage.md` is read, as by an orchestrator with `usage = true` whose sj 0.7.1 answers `unrecognized subcommand 'usage'`
- **THEN** it says "When `sj usage` is missing (it was added in sj 0.8.0) or fails, carry on without usage"
- **AND** its "Each feature" item says "write `no usage` in the batch record and archive the session as usual"
- **AND** its "The token budget" item says "with a `token_budget`, tell the user once in the batch that it can't be checked, hold no feature for it, and go on"
- **AND** its "The end of the batch" item says "show the totals you have, name what has no usage, and finish the batch"

#### Scenario: SKILL-144 A feature over budget is still held when sj usage works
- **WHEN** the `## The token budget` section of the installed `sj-orchestrate/usage.md` is read
- **THEN** it says "Hold a feature whose total passes `token_budget`" and "Send go only on the user's answer"

#### Scenario: SKILL-166 One unknown session doesn't turn usage off for the batch
- **WHEN** the `## Without usage` section of the installed `sj-orchestrate/usage.md` is read, as by an orchestrator that got `error   no Claude Code session <id> in this repository's transcripts` for one of its features
- **THEN** after the rules for a missing or failing `sj usage` it says "The error `no Claude Code session <id>` is not such a failure: only that session is unknown, perhaps because it has just started"
- **AND** it says "On a budget check, name its feature to the user once in the batch, don't hold it, keep checking the others, and try it again the next time you wake"
- **AND** it says "Write `no usage` for a session only if it is still unknown when you record its usage"

### Requirement: sj-apply expects the unarchived failure at its gate run
The gate step of the installed `sj-apply` skill SHALL say that an `unarchived` failure is expected
there, and that the change is archived with `sj-finish` after the final review.

#### Scenario: SKILL-142 The gate step explains the unarchived failure
- **WHEN** the `## Gate, once` section of the installed `sj-apply` skill is read
- **THEN** it says "An `unarchived` failure is expected here: `sj-finish` archives after the final review."

### Requirement: sj-finish names the setting for archiving after the merge
The archive step of the installed `sj-finish` skill SHALL tell a project that archives after the
merge to set `[gate] unarchived = "warn"` in `specjutsu.toml`.

#### Scenario: SKILL-145 sj-finish names the setting for archiving after the merge
- **WHEN** the `## 2. Archive` section of the installed `sj-finish` skill is read
- **THEN** it says "If the project archives after merge instead, set `[gate] unarchived = "warn"` in `specjutsu.toml` and do this step on the default branch once the PR has merged."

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

### Requirement: sj-clarify settles the plan review before it asks for approval
The shipped sj-clarify skill SHALL have a numbered plan review step right before its approval
step. When `sj next <change>` lists `plan` in its `review:` line, the step SHALL have a fresh
`sj-review` review the change in plan mode, for `Size: small` and `Kind: bug` changes too, and
SHALL have its findings settled before the user is asked to approve. It SHALL skip the review once
a test for the change is committed or one of its tasks is closed. After the last round, findings
still open SHALL go to the user to decide. When the user asks for a change instead of approving, the
step SHALL run again before the next ask.

#### Scenario: SKILL-150 The plan review comes before the approval
- **WHEN** the shipped sj-clarify SKILL.md is read
- **THEN** the numbered step right before its last step says to start `sj-review` in plan mode when
  the `review:` line lists `plan`, "for small and bug changes too", and to skip it once a task is
  closed or a `test(<ID>): red` commit exists for the change
- **AND** the last step says to ask the user to approve once `sj spec check` is clean "and the plan
  review is settled", and, if the user asks for a change, to repeat the plan review step before
  asking again

#### Scenario: SKILL-151 Findings are fixed, reviewed again, and at the last round go to the user
- **WHEN** the plan review step of the shipped sj-clarify SKILL.md is read
- **THEN** it says to fix findings with `sj-propose`, to ask the user about a finding only the user
  can decide, and to start a fresh reviewer after the fixes, for at most the rounds in the
  `review:` line
- **AND** it says that if the last round is still `CHANGES_REQUESTED`, to tell the user the open
  findings and each side's view, and to let the user decide

#### Scenario: SKILL-152 The plan review works without named subagents
- **WHEN** the plan review step of the shipped sj-clarify SKILL.md is read
- **THEN** it says to give the reviewer the change's name and none of your reasoning, and to use a
  general subagent when the tool has no named ones
- **AND** it says that with no subagents at all, the agent reviews the plan itself from the files in
  plan mode and tells the user so when it asks for approval

### Requirement: A settled plan review is recorded as a commit
The shipped sj-clarify skill SHALL have the agent record a settled plan review by committing the
change folder, and nothing else, with the subject `spec(<change>): plan reviewed`, on the change's
branch and never on the default branch. New files in the folder SHALL be part of that commit. It
SHALL say how to find that commit and compare the change folder with it, that no such commit means
the plan has not been reviewed, and that the plan counts as reviewed and unchanged when only the
`approval` file, `Files:` lines or IDs renumbered by `sj ids rebase` differ.

#### Scenario: SKILL-153 The record is written and can be checked
- **WHEN** the plan review step of the shipped sj-clarify SKILL.md is read
- **THEN** before it starts a review it gives
  `git log -1 --format=%H --fixed-strings --grep="spec(<change>): plan reviewed"`,
  `git diff <that commit> -- <spec_root>/changes/<change>` and
  `git status --short -- <spec_root>/changes/<change>`, and says to go on to the approval step when
  only the `approval` file, `Files:` lines or IDs renumbered by `sj ids rebase` changed since that
  commit
- **AND** it says that when the first command prints nothing, the plan has not been reviewed: run
  the review
- **AND** after the review is settled it gives `git add <spec_root>/changes/<change>`, then
  `git commit --allow-empty -m "spec(<change>): plan reviewed" -- <spec_root>/changes/<change>`, and
  says to commit on the change's branch, never the default branch

### Requirement: sj-apply does not repeat a plan review
The shipped sj-apply skill SHALL, before task 1 and when the `review:` line lists `plan`, check the
plan review's record as sj-clarify's plan review step says. When the plan was reviewed and has not
changed since, it SHALL NOT review it again. Otherwise it SHALL run that step before any test.

#### Scenario: SKILL-155 sj-apply reviews only a plan with no current record
- **WHEN** the `## Plan review` section of the shipped sj-apply SKILL.md is read
- **THEN** it says to check the record before task 1 as step 5 of `sj-clarify` says, not to repeat
  the review for a plan "reviewed and unchanged since", and otherwise to run step 5 before any test
- **AND** step 5 of the shipped sj-clarify SKILL.md is the plan review step

### Requirement: A feat commit names only scenarios with a red commit
The prompts, agent files and skills that have an agent commit `feat(<ID>): green` SHALL say to name only
IDs with an earlier `test(<ID>): red` commit, never a `[keep]` one, and to commit work on a `[keep]`
scenario alone as `refactor(<ID>): …`. The installed `sj-apply/SKILL.md` SHALL give the controller the
same limit, count a line about a task's commit against closing the task, and have it run `sj verify`
before a push. The installed `sj-finish/SKILL.md` SHALL run `sj verify` before it merges the default
branch and again right before the push, and say to reword a commit with a `no-red-commit` line first.

#### Scenario: SKILL-158 Whoever writes the code names only scenarios with a red commit
- **WHEN** the installed `sj-apply/implementer-prompt.md`, `sj-apply/single-prompt.md` and
  `sj-debug/SKILL.md`, and the agent files `sj-implement.md` and `sj-single.md`, are read
- **THEN** each says "Name only IDs with an earlier `test(<ID>): red` commit, never a `[keep]` one", and
  "commit work on a `[keep]` scenario alone as `refactor(<ID>): …`"

#### Scenario: SKILL-159 The controller knows the limit
- **WHEN** the installed `sj-apply/SKILL.md` is read
- **THEN** its step 3 says "`feat(<ID>): green`, naming only IDs with a red commit", and its step 6 says
  "no problem line for its scenarios or commits" and "Push only after `sj verify`"

#### Scenario: SKILL-160 sj-finish checks before the merge and before the push
- **WHEN** the installed `sj-finish/SKILL.md` is read
- **THEN** its step 1 says, before `git merge origin/<default>`, "Run `sj verify` and reword a
  commit with a `no-red-commit` line now: after the push only rewriting history can", and its step 3 says
  "Right before the push, run `sj verify`"

### Requirement: The approved commit is the PR's head
When a final `sj-review` approved the change, the installed `sj-finish/SKILL.md` SHALL have a fresh
`sj-review` check what came after that approval: the archive and any merge before the push, and a CI fix
before the merge. The `sj-finish` subagent, which can't start a reviewer, SHALL be told in its brief
the approved commit, or that there was no final review, and SHALL report a commit without approval back.

#### Scenario: SKILL-161 What follows the approval is reviewed too
- **WHEN** the `## 3. Open the PR` section of the installed `sj-finish/SKILL.md` and the agent file
  `sj-finish.md` are read
- **THEN** after the item on `git fetch origin` and before the one that pushes the branch, the section
  says "When a final `sj-review` approved the change, the approved commit must be the PR's head: have a
  fresh `sj-review` check what came after the approval (archive, merge) before the push, and a CI fix before the merge"
- **AND** the section says the subagent's brief "names the approved commit or `no final review`", and the agent file says
  "Unless your brief names the last commit as approved or says `no final review`, stop before the
  first push and report it back" and "After a CI fix, report the new head as not yet approved"

### Requirement: A fix covers the finding's whole class
The installed `sj-apply` skill SHALL have a fix for a review finding cover every case of the finding's
class, not only the case it names: within the task, or within the change for a finding of the final
review. It SHALL have the re-review check the class. The installed `sj-review/SKILL.md` SHALL count the
other cases as part of the fix when a review is received.

#### Scenario: SKILL-162 The fix covers every case of the class
- **WHEN** the `### 5. The fix loop` section of the installed `sj-apply/SKILL.md`, the installed
  `implementer-prompt.md` and `test-writer-prompt.md`, the agent files `sj-implement.md` and
  `sj-tests.md`, and the `## Receiving a review` section of the installed `sj-review/SKILL.md` are read
- **THEN** the fix-loop section says "A fix covers every case of the finding's class, not only the one
  named"; both prompts and both agent files say "Fix every case of a finding's class in this task, or in
  the change for a final-review finding, not only the one named" and "name a case outside it in your
  report"; the implementer prompt's rule on files outside the task's scope says "except for other cases
  of a final-review finding's class"; and `sj-review` says "Other cases of the same mistake are part of the fix"

#### Scenario: SKILL-163 The re-review checks the class
- **WHEN** the installed `sj-apply/re-review-prompt.md` is read
- **THEN** it says "Look for other cases of the finding's class in the files of this task, or of the
  change for a final-review finding: one left makes it `not fixed`"; its rule on reading only the new commits says "except to look for other cases of a
  finding's class"; and its rule on not reopening accepted parts says "except for another case of an
  earlier finding's class"

### Requirement: sj-propose compares the requirements with the scenarios
The check step of the installed `sj-propose/SKILL.md` SHALL tell the agent to check each clause of a
SHALL sentence against a named scenario, and to read each `(no-scenario: …)` task against the
requirement it touches.

#### Scenario: SKILL-164 Each SHALL clause and no-scenario task is read against the specs
- **WHEN** the `## 6. Check it` section of the installed `sj-propose/SKILL.md` is read
- **THEN** it says "Check each clause of a SHALL sentence against a named scenario", "a clause with
  none gets a scenario or comes out", "Read each `(no-scenario: …)` task against the requirement it
  touches" and "if it builds part of one, name that part's scenario instead"

### Requirement: Text moved out of sj-propose and sj-finish keeps every rule
specjutsu SHALL ship `sj-propose/existing-tests.md` and `sj-finish/refused-cleanup.md` with the text
moved into them word for word, and each `SKILL.md` SHALL say when to read its file.

#### Scenario: SKILL-165 No rule is lost in the moves
- **WHEN** `sj init --agents claude,codex` runs and the installed skills are read
- **THEN** both `.claude/skills/` and `.agents/skills/` have `sj-propose/existing-tests.md`, holding
  word for word (line breaks aside) the list that the `## From existing tests` section had at commit
  2ab5bd67, from "Run without `--write` first." to "closes every task.", and
  `sj-finish/refused-cleanup.md`, holding the same way the text of `## 4. After the PR merges` at that
  commit from "If `remove` or `-d` refuses, check what is left" to "say so when you ask."
- **AND** the first section says "Read `existing-tests.md` before you run it", and the second says "If
  `remove` or `-d` refuses, read `refused-cleanup.md` before using `--force` or `-D`"

### Requirement: sj-propose keeps one code path's success and failure cases together
The `tasks.md` section of the installed `sj-propose/SKILL.md` SHALL tell the agent to keep a
success case and the failure case the same code path handles in one task, so both can go red
together.

#### Scenario: SKILL-167 A success case and its failure case share a task
- **WHEN** the `## 5. tasks.md` section of the installed `sj-propose/SKILL.md` is read
- **THEN** it says "Keep a success case and the failure case the same code path handles in one
  task, so both can go red together"
