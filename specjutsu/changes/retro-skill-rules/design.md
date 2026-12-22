## Context

A `SKILL.md` body holds at most 6,000 bytes. With `plan-review-before-approval` merged,
`sj-propose` has 10 bytes left, `sj-apply` 159 and `sj-finish` 205. `red-history-before-push`, which
lands first, uses about 45 more in `sj-apply` and 85 in `sj-finish`.

## Goals / Non-Goals

**Goals:** the three rules reach the agent at the step where they apply; no existing rule is lost.

**Non-Goals:** new commands or checks in `sj`; changing how many review rounds run; changing
`sj-review`'s plan mode.

## Decisions

**The archive confirmation sits right before the push**, after the last fetch and merge, not in the
archive step: a merge there makes a new head too. It applies only when `sj next`'s `review:` line lists
`final`. The `sj-finish` subagent can't start a reviewer, so it hands the step back.
*Rejected:* archiving before the final review, because the gate step and `sj-apply` rely on the change
still being open, and a finding would need the archive undone.

**The class rule is written where the fixing happens.** `sj-apply` has little room, so its fix loop
gets one sentence, and the implementer prompt and the agent files of `sj-implement` and `sj-tests`
carry it to the subagent. A fix stays inside the task's scope; a case outside it is named in
the report.

**The re-review may reopen accepted parts for the class.** The re-review prompt says not to reopen
what the earlier review accepted. Another case of an earlier finding is the exception, otherwise the
reviewer could not report it.

**`sj-propose` reads after the two check commands**, because neither compares a clause with a scenario.

**Two texts move word for word** instead of being shortened. Each section keeps the words its tests
require (SKILL-021, SKILL-032) and says when to read the file. `sj-finish` keeps the warning about
`--force` and `-D` in `SKILL.md`.

## Risks / Trade-offs

- One more review per change. -> It covers only what came after the approved commit; PR 243's took 46
  seconds.
- "Class" can be read too widely. -> The rule is bounded by the task's scope.
