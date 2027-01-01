# Retro: prove-ticked-scenarios (PR 338)

Applied on the user's yes: P14, P15 and P16 in `specjutsu/principles.md`.

## Issue-ready reports (not filed)

### sj-apply's fix loop doesn't say where a finding's regression test goes

**What happened.** The fix loop sends a test finding to `sj-tests`, but says nothing about which
scenario the new test is linked to, or what to do when the behaviour already holds on the base
code. A regression test was committed under GATE-283 (ee2df6c1), failed the gate as
`green-on-base`, and was relinked to the `[keep]` GATE-287 (f89a1c67). Task 1.2's tests were
committed as `test(LOOP-268, LOOP-269): red` (ec73a54a) although neither was red on the branch:
the code had landed in task 1.1.

**Suggested change.** In `sj-apply` step 5, say that a finding's regression test is run on the
base code first and linked to a `[keep]` scenario when it passes there, and that a test written
after its code is recorded by the gate's base run, not by a commit titled red.

### A subagent's full-suite run in the background can stall or lose its work

**What happened.** One `sj-implement` run went idle with its fix uncommitted and no test process
running, and had to be resumed by hand. Another was cut off by an app restart with a finished,
uncommitted fix, which the controller verified and committed (6597fe9b). A full-suite run failed
`conf_030_build_from_checkout_shows_commit` only because the controller committed while it ran.

**Suggested change.** The implementer brief says to commit once the task's own tests pass and
before the full-suite run, amending nothing afterwards; `sj-apply` says the controller doesn't
commit in the worktree while a subagent's suite is running.
