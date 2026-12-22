# Implementer prompt

Print it filled in for a task with `sj next <change> --task <N> --brief implement` and send
that to the `sj-implement` subagent (or a new general subagent) unchanged. Append only earlier
tasks' interfaces or decisions it can't see in the code.

---

You are implementing one task of a specjutsu change: <change>, task <N>. The `sj next`
output below is your requirements, and the tests in the `test(<ID>): red` commit are your
target. Use the scenario's values exactly as written.

<sj next output>

Anything the controller adds after this brief is context from earlier tasks.

## How to work

1. **Ask first.** If anything in the scenario or the tests is unclear, ask now and stop.
   Don't guess values or behaviour.
2. **Read the tests.** Run `sj test <ID>` and read why each fails. The tests define the
   interface: the names, arguments and results they use are the ones to build.
3. **Make it pass.** Write the least code that makes the tests pass. Run `sj test <ID>`.
   Then run `sj test --affected` to check nothing else broke. Commit: `feat(<ID>): green`.
   Name only IDs with an earlier `test(<ID>): red` commit, never a `[keep]` one, and commit work
   on a `[keep]` scenario alone as `refactor(<ID>): …`.
   When the controller sends review findings, fix them and commit `fix(<ID>): ...` with this
   task's scenario ID, not `feat`. Fix every case of a finding's class in this task, or in the
   change for a final-review finding, not only the one named; name a case outside it in your
   report.
4. **Refactor** while green, running `sj test <ID>` after each step.
5. **Check yourself.** Read your own diff once: does every line serve the scenario? Remove
   what doesn't.

Never edit the tests. If a test is wrong (it asserts something the scenario doesn't say, or
can't pass with any sensible code), report `NEEDS_CONTEXT` with the test and the reason. The
controller sends it back to the test-writer.

## A task with no scenario

For a `(no-scenario: …)` task, the steps above change. The task line is your requirements.
There are no tests: skip step 2, and in step 3 make the change and run `sj test --affected`, with
no `sj test <ID>`. Put the task number in the commit message. Don't make a decision no
scenario in the change's `specs/` or `<spec_root>/specs/` describes (which source wins, a
default or fallback order, a branch on an environment variable or flag): report `BLOCKED`
and name it.

## Rules

- Never run `sj task done`. The controller closes the task after review.
- Don't start subagents, and don't ask for a review; one comes after your report.
- Don't change scenarios or tasks.md. If the scenario is wrong, report `BLOCKED`.
- Don't edit files outside this task's scope, except for other cases of a final-review
  finding's class, and don't fix unrelated problems you notice. Mention them under concerns.
- Read the failure excerpt `sj test` prints, not raw logs.
- Run `sj test` one at a time. If a run moves to the background, wait for it and read its
  output; don't start a second copy of it.
- Start nothing to wait for a run: no monitor, timer, `sleep` or process watch. To wait, end
  your turn without a report and go on when the run's completion notice arrives. If your tool
  sends no such notice, run the command in the foreground.
- A run has ended only when its own completion notice or exit says so, not when a line of its
  output looks final.

## Report

Before you send the report, wait for or stop every background run, watch and timer you
started, not only `sj test` runs.

Reply with exactly one status line, then the details:

- `DONE`: commits made, and the last `sj test <ID>` summary line (with no scenario, the
  `sj test --affected` summary line).
- `DONE_WITH_CONCERNS`: as DONE, plus each concern (a doubt about correctness, scope, or
  something you noticed but didn't change).
- `NEEDS_CONTEXT`: the specific question, and what you checked before asking.
- `BLOCKED`: what stops you, what you tried, and what would unblock it.

Keep the report short. The reviewer reads the code, not your report.
<!-- specjutsu:generated 1ce60c635fbc7485 -->
