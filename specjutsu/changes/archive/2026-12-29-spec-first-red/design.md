## Context

The hook, `sj task done`, `sj verify` and the gate share one classification, made in
`gate::prepare` from the scenarios on the merge base and at head. Scenarios in an open change on
the merge base count as part of base, so a change merged ahead of its code reads as unchanged, and
then as implemented (GATE-023) once a test links to it. `prepare` already reads each open change's
`tasks.md` on the merge base.

## Goals / Non-Goals

**Goals:** a red run before the code for a scenario merged ahead of it, in all four places.

**Non-Goals:**
- Shared specs: only the local spec root's open changes can hold a waiting scenario.
- Which change the hook gates on. A branch that has commits but hasn't touched the change folder
  still only gets the `no change of this branch` warning. A separate follow-up.
- Letting a specs-only PR pass the gate (it fails `untested` today, and P4 forbids one here).

## Decisions

- **The unticked task on the merge base marks a scenario as waiting.** It covers added and modified
  scenarios, and `sj task done` is what ticks a box, so a ticked box means proven. Rejected: "no
  linked test on base", which misses a modified scenario, whose old test is already there.
- **The gate waits for the branch to take the scenario on** (ticked task, archived change, or new
  or edited test). Archiving counts because `--force` would otherwise move an unbuilt scenario into
  `specs/`, where it never waits again.
  Rejected: classifying every waiting scenario as added, which would fail `untested` on every
  unrelated PR.
- **The hook and `sj task done` don't wait.** They judge the scenarios of the active task (and, for
  the commit-msg hook, those the subject names), before any test or tick exists. `prepare` returns the waiting set; `classify_against_base` applies all of
  it, while `prepare`'s own `changes` applies the taken-on part.
- **`sj drift` follows the gate**, since both read `prepare`'s `changes`: a taken-on modified
  scenario with an unchanged test is `stale-test` (DRIFT-007), which is what it is. DRIFT-007 and
  GATE-250 cover it, with no new drift scenario.
- **"New or edited test"** uses the untouched-test key the gate already uses for GATE-081.

## Risks / Trade-offs

- [Code merged with the box left unticked] → the scenario asks for a red run it can't get, and a
  branch that only ticks the box fails `green-on-base`. Mark it `[keep]` (or tick the box by a
  direct push to the default branch). GATE-196's test has this shape, so its fixture marks
  AUTH-006 `[keep]` in its change on `main`; the scenario text stays.
- [A small edit to the body or attributes of an old test of a waiting modified scenario] → counts as taking it on, and the gate
  fails `green-on-base` for a branch that didn't mean to implement it. Rare: it needs both a
  specs-only merge and an edit to that test.
