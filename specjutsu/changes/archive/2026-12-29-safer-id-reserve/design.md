## Context

`reserve` takes one more than the highest number in any `spec.md` or reservation.
`highest_with_reservations` computes that for `reserve`, `sj spec new` and `sj instructions`.

## Goals / Non-Goals

Goals: don't hand out a number an open change has planned; make a repeated `reserve` harmless.

Non-goals: reading other git refs that no worktree has checked out; changing `sj ids --write` or
`sj ids rebase`; `sj spec check` reporting a number another change's tasks name; having
`sj-propose` run `sj ids reserve` (issue 293).

## Decisions

- **Task lines raise the highest number only.** They are read with the same parser `sj next` uses
  (fenced code skipped, ranges expanded). They don't count as used, so a change's own tasks don't
  use up its reservation. Rejected: scanning every local and remote branch, which is slower and
  picks up abandoned branches.
- **A task line adds no prefix to the list.** Task text such as `UTF-8` or `SHA-256` looks like an
  ID. Rejected: listing every prefix a task names.
- **`reserve` tops up unused numbers.** `n` is how many unused numbers the change should hold. A
  repeat before the scenarios are written prints the same range; after they are written it
  reserves new ones. Rejected: reusing any held range and adding a `--more` flag, which an agent
  has to know about.
- **A change's own task lines count like any other.** With no reservation, `reserve` numbers after
  them; reserve before naming IDs in tasks. Rejected: handing a change the numbers its own tasks
  name, which needs a second way of picking numbers.
- **Held numbers are read under the lock**, so two runs for one change can't both top up.

## Risks / Trade-offs

- A script that called `reserve` twice to hold two blocks now gets one. It can ask for the total,
  up to 100; a change can no longer hold more than 100 unused numbers of a prefix.
- IDS-055 stays as it is: its setup has no task lines, so its "free again" still holds.
- A task line that mentions an ID-like word with a configured prefix skips numbers. Skipped
  numbers cost nothing.
