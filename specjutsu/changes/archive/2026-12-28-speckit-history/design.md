## Context

`speckit::plan_from` sets `finished` from `has_open_task(tasks.md)` alone. Everything after that
(paths, delta or current spec, collision checks) follows from `finished`, so both additions only
change how it is computed. `sj migrate` plans the import through the same function.

## Goals / Non-Goals

**Goals:** history for work the spec header calls done, and for everything on request.

**Non-Goals:** ticking boxes in `tasks.md`; a trace baseline (#271); validating legacy tasks
(#268); a status that reopens a feature whose tasks are all checked.

## Decisions

- **Only done words change the outcome.** Spec Kit's template writes `**Status**: Draft` and many
  projects never update it. Rejected: letting every status decide, which would reopen finished
  features; and letting "In Progress" or "Planned" reopen a fully checked one.
- **The done word ends the value or is followed by punctuation.** `Shipped (v2)` counts,
  `Complete pending review` doesn't. A miss falls back to the boxes, today's behaviour. Rejected:
  matching the first word alone.
- **Both `**Status**:` and `**Status:**`**, only in the header (before the first `##`), outside
  code fences. The first such line counts.
- **`--history`**, not `--all-finished`: the user's choice.
- **A date may follow the done word** (`Completed 2026-05-01`), but no other word or number.
- **`**Created:**` dates the archive too**, so a spec that writes its header that way isn't
  archived under the import date.
- **`sj-core` signatures:** `plan_from` takes `history`; `plan` keeps its signature, and the CLI
  and `migrate` call `plan_from`. `migrate::plan_with` and `diff_with`
  take a `SpecKit { specs, history }` options struct. Rejected: two more positional parameters on
  each.

## Risks / Trade-offs

- [A stale "Done" header hides open work] → the dry run lists each feature as `finished` or
  `open`, and `tasks.md` keeps its unchecked boxes.
- [`Done, except T002` counts as done] → same mitigation.
- [Importing again over an earlier `--write` leaves a feature both open and current, which
  `sj spec validate` reports] → it predates this change (a ticked box does the same); the README
  says to remove the earlier import first.
