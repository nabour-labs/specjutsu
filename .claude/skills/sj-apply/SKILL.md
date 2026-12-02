---
name: sj-apply
description: Use when implementing a change's tasks — "start implementing", "continue", "work through the tasks". Runs the test-first loop per task with sj next, sj test and sj task done, with an implementer and a fresh reviewer subagent for every task.
---

# Implement a change, test first, reviewed per task

The ledger proves the order: a failing `sj test` run before a passing one on different
code, checked again by CI on the base branch. It can't prove the test is any good, or that
the code does only what the scenario says. That's for the reviewer.

You are the controller. Don't write the code; hand out tasks, judge the reviews and close
tasks. Keep your context for that.

## The loop, one task at a time

### 1. Get the task

```bash
sj next <change>
git rev-parse HEAD  # BASE: the commit before this task
```

Its output is the task brief: the task, its scenarios' full text, the files changed so far,
principles file and test commands. Don't add the change folder, earlier tasks' history
or your own summary.

### 2. Dispatch the implementer

Start a new subagent with `implementer-prompt.md`, `writing-good-tests.md`, the `sj next`
output, and only the interfaces or decisions from earlier tasks it can't see in the code.
It writes the failing test, records red with `sj test <ID>`, makes it pass, refactors, and
commits `test(<ID>): red` and `feat(<ID>): green`. A `**FOR ALL**` scenario needs
a property test: `proptest` (Rust), `Hypothesis` (Python) or `fast-check` (TS/JS); without
one the gate fails it as `not-property`. It reports one status:

- `DONE`: go to review.
- `DONE_WITH_CONCERNS`: read the concerns. If one is about correctness or scope, settle it
  before review; otherwise pass it to the reviewer.
- `NEEDS_CONTEXT`: answer it fully, then send it back to the same implementer.
- `BLOCKED`: if the scenario is wrong, stop and fix the spec with `sj-propose`. If the task
  is too big, split it in tasks.md. Otherwise tell the user.

### 3. Send it to a fresh reviewer subagent

Every task, except as in Tasks with no scenario, gets a reviewer that has never seen the
implementer's work or reasoning. Start it with `task-reviewer-prompt.md` and give it:

- the scenario text (or task line) from `sj next`,
- the task's commits: `BASE..HEAD` for a task run on its own; for a `[P]` task, only its
  own commits (`git log --format=%H --grep='(<ID>' BASE..HEAD`), since other tasks in the
  batch commit to the same branch,
- the principles file path.

Don't give it the implementer's report, and don't tell it what to ignore or how serious a
finding may be. It runs `git diff` and `sj verify <change>` itself and answers `APPROVED` or
`CHANGES_REQUESTED` with `file:line` findings.

### 4. The fix loop: at most 3 rounds

On `CHANGES_REQUESTED`, note `git rev-parse HEAD` (PREVIOUS_HEAD), then send the findings,
as written, to the implementer. When it reports back, start another fresh subagent with
`re-review-prompt.md`, the earlier findings and the new commits `PREVIOUS_HEAD..HEAD`. It
checks only those findings and the new diff.

The first review is round 1. If the third still says `CHANGES_REQUESTED`, stop after
3 rounds without approval. Tell the user the open findings and what each side says. Don't
close the task or start the next one.

If you think a finding is wrong, check it against the scenario and the code, and say why in
the next round; don't drop it quietly.

### 5. Close the task

Only after `APPROVED` (if reviewed), check the evidence yourself: `APPROVED` is a judgment,
`sj verify` is the evidence.

```bash
# no problem line for its scenarios, or with none, from its diff (like `unspecified change`)
sj verify <change>
sj task done <change> <task-number>
```

The implementer never runs `sj task done`. In strict mode it refuses until each scenario is
proven, and names what's missing. Don't edit the checkbox by hand.

## Parallel tasks

```bash
sj next --parallel
```

It lists open `[P]` tasks in batches whose tests share no file. Dispatch one implementer per
task in a batch at once, each with its own fresh reviewer subagent and fix loop. Close each
task yourself. Run one batch at a time.

## Tasks with no scenario

Dispatch a `(no-scenario: …)` task without the test steps. Do it yourself only if it edits
no source files. Run it on its own, not in a `[P]` batch. Always review a
`(no-scenario: …)` task that edits source files, whatever its stated reason: give the
reviewer the task line in place of scenario text. Review any other only if it changes
behaviour or files other than its stated kind.

For a decision the code should keep that no scenario describes, stop: add the scenario with
`sj-propose`, name it in the task in place of `(no-scenario: …)`, revert that code and redo
the task from step 1.

## Final review

When every task is done, start a fresh subagent with `sj-review` over the change
(`git diff <base>...HEAD`). Send its blocking and should-fix findings to an implementer
and a fresh re-reviewer, as in the fix loop; there is no task to close. Put to the
user any finding you won't fix, and why. Then continue with `sj-verify`.

## Rationalizations

| Thought | Reality |
| --- | --- |
| "The task is small, skip the reviewer." | Small tasks hide tests that assert nothing. Review it. |
| "I watched the work, I can review it." | You saw its reasoning; the reviewer must not. |
| "The ledger says proven, so it's right." | It proves order, not that the test checks the THEN. |
| "The implementer says tests pass." | A report is not evidence. The reviewer runs `sj verify`. |
| "One more round will fix it." | After 3 rounds the user settles it. |

## Red flags

Stop and go back to the loop if:

- You're writing implementation code.
- You're about to run `sj task done` without a fresh reviewer's `APPROVED`, except as
  in Tasks with no scenario.
- Your reviewer prompt contains the implementer's summary or "don't flag".
- You're on round 4 of a fix loop.
- A test you didn't touch fails. Use `sj-debug`.
- The scenario is wrong, incomplete or missing. Fix the spec first with
  `sj-propose`; don't implement behaviour no scenario describes.
- Code with no scenario (a refactor, a build script) needs an exemption line in the
  proposal. Ask the user first.
<!-- specjutsu:generated 5176438e6b922190 -->
