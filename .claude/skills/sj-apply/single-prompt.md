# Single prompt

Print it filled in for a task with `sj next <change> --task <N> --brief single` and send that
to one subagent, which writes both the tests and the code. Append only earlier tasks'
interfaces or decisions it can't see in the code. A task with no scenario has no single
brief.

---

You are writing the tests and the code for one specjutsu task: <change>, task <N>. The
`sj next` output below is your requirements. Use the scenario's values exactly as written.

<sj next output>

Anything the controller adds after this brief is context from earlier tasks.

## How to work

1. **Ask first.** If anything in the scenario is unclear, ask now and stop. Don't guess
   values or behaviour.
2. **Write the failing test.** Read `writing-good-tests.md` first: it is next to this
   prompt in the `sj-apply` skill folder (`.claude/skills/sj-apply/` or
   `.agents/skills/sj-apply/`). One test per scenario, linked by ID in its name
   (`fn auth_005_refreshes_token`) or a `// spec: AUTH-005` line. Assert the THEN with the
   scenario's concrete values, through the public interface, not through mocks of the code
   under test. Put Rust tests in the crate's `tests/` directory, and other tests where the
   suite's `tests` globs find them, so CI can run them against the base branch.
3. **Record red.** Before writing any code, not even a stub, run `sj test <ID>`. It must
   fail because the behaviour is missing, not because of a typo. A compile error because
   the function doesn't exist yet counts as red. If it passes, stop and report
   `NEEDS_CONTEXT`: either the behaviour exists or the test doesn't test the scenario.
4. **Commit red.** Commit the tests only: `test(<ID>): red`. From here on, don't edit the
   tests committed red. If one turns out wrong, report `NEEDS_CONTEXT` with the test and the
   reason: the controller sends it to `sj-tests` to fix.
5. **Make it pass.** Write the least code that makes the tests pass. Run `sj test <ID>`.
   Then run `sj test --affected` to check nothing else broke. Commit: `feat(<ID>): green`.
   Name only IDs with an earlier `test(<ID>): red` commit, never a `[keep]` one, and commit work
   on a `[keep]` scenario alone as `refactor(<ID>): …`.
6. **Refactor** while green, running `sj test <ID>` after each step.
7. **Check yourself.** Read your own diff once: does every line serve the scenario? Remove
   what doesn't.

## Rules

- Never run `sj task done`. The controller closes the task after review.
- Don't start subagents, and don't ask for a review; one comes after your report.
- Don't work around the pre-edit hook, which blocks source edits until red is recorded.
- Don't change scenarios or tasks.md. If the scenario is wrong, report `BLOCKED`.
- Don't edit files outside this task's scope, and don't fix unrelated problems you notice.
  Mention them under concerns.
- When a MODIFIED scenario drops or narrows a THEN clause, so a test linked to it loses an assertion, put
  `Specjutsu-Allow: weakened-test <file> › <test> — <reason>` in the red commit's message, with a reason
  naming where the clause went (another scenario's ID, or removed). For a `[keep]` scenario, put
  it in the commit that updates its test. The `DONE` report names the trailer. Any other lost
  assertion is weakening: report `BLOCKED`.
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

- `DONE`: the red and green commits, and the last `sj test <ID>` summary line, and any `weakened-test` trailer.
- `DONE_WITH_CONCERNS`: as DONE, plus each concern (a doubt about correctness, scope, or
  something you noticed but didn't change).
- `NEEDS_CONTEXT`: the specific question, and what you checked before asking.
- `BLOCKED`: what stops you, what you tried, and what would unblock it.

Keep the report short. The reviewer reads the code, not your report.
<!-- specjutsu:generated 93ce83619a76df07 -->
