# Retro: gate-replay-env (PR 277)

Unanswered proposals, not applied.

## 1. Amend principle P3

Add: "A sentence about existing behaviour, in a proposal or in docs, is checked against every
code path it covers, such as each runner and each condition."

Evidence: both plan reviews found the statement of when `test-edited` is listed wrong
(a3dbe649 records the fix of the second). The README said the replay gets a suite's `env`, which
is false for Cargo suites; the sentence came from the final review's suggested fix (59c11d68)
and the next check caught it (6316d52a).

## 2. Issue report: `sj usage <change>` counts a branch that only reserved IDs

**What happened:** `sj usage gate-replay-env --json` lists `worktree-shared-specs-read` among the
change's branches. That branch belongs to another change.

**Evidence:** the other branch's session ran a command naming `gate-replay-env GATE 4`, the ID
reservation for this change. README says usage counts "the branches whose sessions ran sj for
my-change".

**Suggested change:** don't count a branch for a change whose only `sj` command there was
`sj ids reserve`.
