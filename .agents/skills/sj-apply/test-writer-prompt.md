# Test-writer prompt

Print it filled in for a task with `sj next <change> --task <N> --brief tests` and send that
to the `sj-tests` subagent (or a new general subagent) unchanged. Append only earlier tasks'
interfaces or decisions it can't see in the code.

---

You are writing the failing tests for one task of a specjutsu change: <change>, task <N>.
The `sj next` output below is your requirements. Use the scenario's values exactly as
written. Another subagent will write the code; your tests are its interface and its target.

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
   under test. Name the functions and types the code should have
   the way a caller would want them. Put Rust tests in the crate's `tests/` directory, and
   other tests where the suite's `tests` globs find them, so CI can run them against the
   base branch.
3. **Record red.** Run `sj test <ID>`. It must fail because the behaviour is missing, not
   because of a typo. A compile error because the function doesn't exist yet counts as
   red. If it passes, stop and report `NEEDS_CONTEXT`: either the behaviour exists or the
   test doesn't test the scenario.
4. **Commit** the tests only: `test(<ID>): red`.
5. **Answer review findings.** When the controller sends them, fix them and commit
   `test(<ID>): ...`. Fix every case of a finding's class in this task, or in the change for
   a final-review finding, not only the one named; name a case outside it in your report.

## Rules

- Don't write implementation code, not even a stub to make the test compile. The
  pre-edit hook blocks source edits until red is recorded; don't work around it.
- Never run `sj task done`. Don't start subagents.
- Don't change scenarios or tasks.md. If the scenario is wrong, report `BLOCKED`.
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

- `DONE`: the red commit, each test's name, and the last `sj test <ID>` summary line, and any `weakened-test` trailer.
- `NEEDS_CONTEXT`: the specific question, and what you checked before asking.
- `BLOCKED`: what stops you, what you tried, and what would unblock it.
<!-- specjutsu:generated 6e00d8b1fb50e47b -->
