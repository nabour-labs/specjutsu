## Context

A `SKILL.md` body holds at most 6,000 bytes. With `plan-review-before-approval` merged,
`sj-propose` has 10 bytes left, `sj-apply` 159 and `sj-finish` 205. `red-history-before-push`, which
lands first, uses 75 more in `sj-apply` and 118 in `sj-finish`. Drafted on the real files, all fit
after both changes: `sj-apply` 5,988 bytes, `sj-finish` 5,994, `sj-propose` about 5,700.

## Goals / Non-Goals

**Goals:** the three rules reach the agent at the step where they apply; no existing rule is lost.

**Non-Goals:** new commands or checks in `sj`; changing how many review rounds run; changing
`sj-review`'s plan mode.

## Decisions

**The archive confirmation sits right before the push**, after the last fetch and merge, not in the
archive step: a merge there makes a new head too. It applies only when a final review approved the
change. The condition isn't "`review:` lists `final`", because `sj next` no longer prints that line once
every task is done. The reviewer reads the commits since the approved one, not the whole change again. A finding is
fixed and checked again; one that changes a scenario goes to the user, as always. A CI fix moves the
head too, so it is checked before the merge; the push itself needs no new ask, as today. The
`sj-finish` subagent can't start a reviewer, so its brief names the approved commit and it reports
back.
*Rejected:* archiving before the final review, because the gate step and `sj-apply` rely on the change
still being open, and a finding would need the archive undone.

**The class rule is written where the fixing happens.** `sj-apply` has little room, so its fix loop
gets one sentence, and the implementer and test-writer prompts and the agent files of `sj-implement` and
`sj-tests` carry it to the subagent. A fix stays inside the task, or inside the change for a finding of
the final review; a case outside is named in the report. `sj-review`'s "Don't make changes nobody asked
for" would forbid it, so that rule says other cases are part of the fix. The implementer prompt's rule on files outside the
task's scope gets the same exception; `single-prompt.md`'s stays, since findings never go to
`sj-single`.

**The re-review may look past the new commits for the class.** Its prompt says to read only the new
commits and not to reopen what the earlier review accepted. Another case of an earlier finding is the
exception to both, otherwise the reviewer could not find or report it.

**`sj-propose` reads after the two check commands**, because neither compares a clause with a scenario.

**Two texts move word for word** instead of being shortened. Each section keeps the words its tests
require (SKILL-021, SKILL-032) and says when to read the file. `sj-finish` keeps the warning about
`--force` and `-D` in `SKILL.md`.

**Text that stays.** `docs/skill-evals.md` describes past evaluation cases. `feature-brief.md` and
`sj-orchestrate` already ask for approval on the current head. `sj-finish.md` keeps fetching and merging
before a PR: the new stop comes after that.

## Risks / Trade-offs

- One more review per change. -> It covers only what came after the approved commit; PR 243's took 46
  seconds. A CI fix adds another.
- "Class" can be read too widely. -> The rule is bounded by the task, or by the change after the final review.
