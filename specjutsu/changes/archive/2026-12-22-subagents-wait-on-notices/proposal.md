## Why

A subagent that `sj-apply` dispatches starts timers, monitors and watch loops to wait for its own
background run, takes a line of output for the end of the run, and reports while work it started
is still running. The controller then acts on a report that isn't final, or waits on a loop that
never ends.

Four merged changes showed it:

- PR 238: an implementer reported `DONE` while `sj test --affected` was still running, because its
  monitor's grep matched earlier output.
- PR 239: an implementer said nothing was running, but six `sleep 280`..`sleep 295` timers were.
  Its brief had the SKILL-137 rule.
- PR 240: an implementer started four `pgrep` monitors that matched their own shell.
- PR 242: a fix subagent said it had stopped everything while the app still showed its background
  work.

**Root cause:** the prompts say what to wait for, never how. `test-writer-prompt.md`,
`implementer-prompt.md` and `single-prompt.md` say "wait for it and read its output". The way that
starts nothing, ending the turn without a report until the run's completion notice arrives, is
written nowhere, so subagents invent a wait. The agent files of `sj-tests`, `sj-implement`,
`sj-single` and `sj-review` have the same gap. The transcripts of this project's sessions on one Mac,
read on 2026-12-22, show it:

- 110 subagents made 408 `Monitor` calls. At least 390 were sleep timers or loops watching a run.
- 64 subagents sent a report while the app showed their background work still running.
- 100 subagents ended their turn without a report while a run was going. All 100 later reported.

Nothing in `SKILL.md` has the controller notice it either, although the app says so in the
subagent's notification ("is waiting on its own background work").

**Why the tests missed it:** SKILL-055, SKILL-137 and SKILL-138 check that the prompts say to wait,
not how to wait or when a run has ended.

Kind: bug

## Current Behaviour

- The three prompts name no way to wait, and don't say what shows that a run has ended.
- `test-writer-prompt.md` lacks the SKILL-137 rule: end background work before the report.
- `sj-apply/SKILL.md` lets the controller act on a report whose sender still has work running.

## Expected Behaviour

- The three prompts say to start nothing to wait for a run, to end the turn without a report until
  the run's completion notice arrives, and that only that notice or the run's exit ends it.
- All three have the SKILL-137 rule.
- The agent files of `sj-tests`, `sj-implement`, `sj-single` and `sj-review` say how to wait too.
- The controller doesn't count a report while the app shows that subagent's background work still
  running.
- `SKILL.md` has 2 bytes left of its 6,000, so the rules for tasks with no scenario move word for
  word to `sj-apply/no-scenario-tasks.md`. `SKILL.md` keeps the always-review rule and says when to
  read the file.

## Clarifications

- Should the controller check too, and may a section move to make room? → Yes, both (option a, the
  user's answer on 2026-12-22).
- Should `sj-tests`, `sj-implement` and `sj-single` lose the `Monitor` tool? → No. It is a possible
  follow-up if timers still appear.
- Should the agent files get the rule too? → Yes (the user's answer on 2026-12-22).

## Unchanged Behaviour

- The rule for a background `sj test` run: wait for it and read its output (SKILL-138).
- The SKILL-137 sentence, as it stands in the implementer and single prompts.
- Every rule for a `(no-scenario: …)` task.

## Impact

`skills/sj-apply/` and its copies under `crates/sj-adapters/assets/skills/`, `.claude/skills/` and
`.agents/skills/`; the reference list in `crates/sj-adapters/src/claude.rs`; tests in
`crates/sj-adapters/tests/skills.rs` and
`crates/sj-cli/tests/it/stage_models.rs`; the agent files in `adapters/claude/agents/` and their copies;
`README.md`; `CHANGELOG.md`.
