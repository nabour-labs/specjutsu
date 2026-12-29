## Context

`hook::decide_with`, `hook::session_start` and `sj next` take `next::pick`, the first open change
in name order with an unchecked task.

## Goals / Non-Goals

**Goals:** a branch is gated by its own change; no silent pass for want of one.

**Non-Goals:** requiring a red run for scenarios that are already on the merge-base. A change
whose specs landed on the default branch before its implementation still needs none
(ADAPT-048).

## Decisions

- **Belongs to the branch = the change folder differs from the merge-base.** Rejected: the branch
  name, which need not match the change name; `Files:` alone, which overlaps between changes.
- **`Files:` only breaks a tie between changes that belong.** Rejected: letting a match claim an
  untouched change. On a branch with commits its scenarios are on the merge-base and so would pass
  silently; where `HEAD` is the merge-base the match is ignored by choice, for one simple order.
- **A branch whose changes have no open task is warned**, also where `HEAD` is the merge-base.
  Rejected: falling back to another change, which is the refusal this change removes.
- **The skill text stays.** `sj-propose` says how to write a `Files:` line, and the tie-break asks
  nothing different of it. README and the manual describe the second use.
- **The git hook finds the branch's changes once per project**, not once per staged file.
- **Warn, don't block, when none belongs** (the user's choice). Rejected: blocking, which stops
  cleanup edits after archiving.
- **The pick always uses the default branch**, not `sj next --base`, so that it matches the
  hooks, which take no base.
- **`sj next` and session-start fall back to the first by name** where the hook would warn, so
  that a branch implementing a change already on the default branch can still find its task.
- **Git is asked only about `<spec_root>/changes`**, and only when a change is open.

## Risks / Trade-offs

- A branch implementing a change already on the default branch gets the warning until it first
  edits that change folder, such as with `sj task done`. It was not gated before either.
- Stacked branches carry the lower branch's change too. `Files:` usually separates them; if not,
  the first by name gates and the refusal names it.
- Each source edit costs a few git processes, about 0.1 s measured on this repository's machine.
