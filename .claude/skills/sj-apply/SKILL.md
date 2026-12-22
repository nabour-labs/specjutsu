---
name: sj-apply
description: Use when implementing a change's tasks — "start implementing", "continue", "work through the tasks". Runs the test-first loop per task with sj next, sj test and sj task done, with a test-writer and an implementer (or one subagent for both) and a fresh reviewer.
---

# Implement a change, test first, reviewed

You are the controller: don't write code; hand out tasks, judge reviews, close them.

**Subagents.** Dispatch `sj-tests`, `sj-implement`, `sj-single` and `sj-review` by name, on
`specjutsu.toml`'s `[models]`. Without them, use a general subagent, same prompt.
A subagent's report doesn't count while the app shows its background work still running: wait
for its next notice. If only a timer or watch is left, tell the subagent to stop it.

**Review settings.** Follow `sj next`'s `review:` line: `plan` adds plan review, `per-task`
reviews each task, `final` runs final review, and `<N> rounds` caps each fix loop.

## Plan review (when `review:` lists `plan`)

Before task 1, check the record as step 5 of `sj-clarify` says. If the plan is reviewed and
unchanged since, don't repeat the review. Otherwise run step 5 before any test. Then go on to the
loop, whose step 1 checks the approval.

## The loop, one task at a time

### 1. Get the task

Before task 1, run `sj status <change>`; if it shows `approval: changed`, or
`approval: unapproved` in strict mode, stop and ask the user; if yes, run
`sj spec approve <change>`.

Run `sj next <change>`; before a no-scenario task, note `git rev-parse HEAD` for its
review's `--since`. A brief is `sj next <change> --task <N> --brief <stage>`.
It fills the stage prompt (`test-writer-prompt.md`, `implementer-prompt.md`,
`single-prompt.md`, `task-reviewer-prompt.md`, `re-review-prompt.md`). Send it unchanged, adding only earlier tasks' interfaces or decisions the code
doesn't show, or a re-review's findings.

Follow its `pairing:` line. `split`: steps 2 and 3. `single`: send `sj next --brief single`
to `sj-single` (statuses as in step 3; a wrong committed test goes to `sj-tests`), then step 4.

### 2. Tests: `sj-tests`

Send `sj next --brief tests`. It reads `writing-good-tests.md`, writes the failing tests,
records red with `sj test <ID>` and commits `test(<ID>): red`. A `**FOR ALL**` scenario
needs a property test (`proptest`, `Hypothesis`, `fast-check`), or the gate fails it
(`not-property`).

### 3. Code: `sj-implement`

Send `sj next --brief implement`. It makes the tests pass without editing them and commits
`feat(<ID>): green`, naming only IDs with a red commit. Each reports one of:

- `DONE`: go on.
- `DONE_WITH_CONCERNS`: read them; settle correctness or scope ones before review. A
  task reported `DONE_WITH_CONCERNS` is always reviewed.
- `NEEDS_CONTEXT`: answer fully and resend it to the same subagent. If a test passed
  before any code, the test or scenario is wrong: settle it first.
- `BLOCKED`: if the scenario is wrong, fix the spec with `sj-propose`, then the user
  approves it again; if the task is too big, split it in tasks.md; else tell the user.

Never edit a scenario to make a test pass without the user's yes.

### 4. Review: a fresh reviewer subagent (when `review:` lists `per-task`)

Start `sj-review` with `sj next --brief review` (`--since` step 1's HEAD for a
no-scenario task); it must not have seen the work. Add no subagent reports, nor what to ignore.

Without `per-task`, skip this step unless the task is `single`, a `(no-scenario: …)` task
that edits source, or reported `DONE_WITH_CONCERNS`.

### 5. The fix loop: at most the `review:` rounds (default 2 rounds)

On `CHANGES_REQUESTED`, note `git rev-parse HEAD` and send the findings, as written, to
`sj-implement` (`sj-tests` for a test finding), never `sj-single`. A fix covers every case
of the finding's class, not only the one named. Then start a fresh `sj-review` with
`sj next --brief re-review --since <that HEAD>`, the findings appended. The first review is
round 1. If the last round is `CHANGES_REQUESTED`, stop and tell the user the open findings
and each side's view. If a finding is wrong, say why next round, never drop it quietly.

### 6. Close the task

After `APPROVED` (if reviewed), check yourself:

```bash
sj verify <change> # no problem line for its scenarios or commits (or, with none, its diff)
sj task done <change> <task-number>
```

Only you run `sj task done`; never edit the checkbox. Push only after `sj verify`.

## Parallel tasks

`sj next --parallel` lists `[P]` tasks in batches sharing no test file. Run a batch at
once, each with its own subagents and fix loop.

## Tasks with no scenario

Before a `(no-scenario: …)` task, read `no-scenario-tasks.md`. Always review a
`(no-scenario: …)` task that edits source files, whatever its stated reason.

## Gate, once

After the last task, before any final review, commit and run `sj gate --base <default branch>`.
A `green-on-base` goes to `sj-tests`. Run it again if a fix changes a test or scenario.
An `unarchived` failure is expected here: `sj-finish` archives after the final review.

## Final review (when `review:` lists `final`)

Start `sj-review` with its skill in final mode (what
crosses tasks), giving it the `review:` line, over `git diff <base>...HEAD`; with
`per-task`, tell it each task was reviewed alone. Send blocking and should-fix findings
through the fix loop. Tell the user any finding you won't fix and why. Then `sj-verify`.

Without `final`, a fix after the task's review goes to a fresh
`sj-review`.

## Rationalizations

| Thought | Reality |
| --- | --- |
| "I watched it, I can review it." | You saw its reasoning; the reviewer must not. |
| "The implementer says tests pass." | A report is not evidence. Run `sj verify`. |
| "The ledger says proven, so it's right." | It proves order, not that the test checks the THEN. |
| "The implementer can fix the test." | Test findings go to `sj-tests`. |

## Red flags

Back to the loop if:

- You're writing code, or a green commit changed a test file.
- You're about to run `sj task done` without `APPROVED` on a reviewed task.
- Your reviewer prompt has a subagent's summary or "don't flag".
- A test you didn't touch fails. Use `sj-debug`.
- Code with no scenario needs an exemption line in the
  proposal; ask the user.
<!-- specjutsu:generated 89bf487d394a2d1b -->
