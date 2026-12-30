## Context

`next::gate` takes only the branch's own changes once `HEAD` has left the merge-base
(ADAPT-133..137). GATE-246 made the hook require a red run for waiting scenarios, but only for
the change the gate picks.

## Goals / Non-Goals

**Goals:** a red run before source edits on a branch implementing a change already on the
default branch, without going back to judging edits by another branch's change.

**Non-Goals:**

- A change with no `Files:` line, and files outside every such line: nothing ties the edit to a
  change, so it stays a warning.
- Where `HEAD` is the merge-base, and without git: the first open change by name still gates.
- `sj next` and the session-start line, which already take the first by name here.
- Shared specs: only the local spec root's changes hold waiting scenarios.

## Decisions

- **A `Files:` match claims the edit** (the user's choice). Rejected: claiming by a new or edited
  linked test, which still lets code be written before any test; both rules, more to explain
  for little more cover; only a louder warning, which leaves the gap.
  The hook-picks-branch-change design rejected letting a match claim an untouched change, because
  its scenarios would pass silently. Since GATE-246 they need a red run, so that reason is gone.
- **Only a branch with no folder under `changes/` differing is claimed.** A branch that wrote,
  revised or archived a change has spec work of its own, so review fixes after `sj-finish`
  archives its change aren't held by someone else's. Rejected: "no open change is its own",
  which blocks exactly those fixes.
- **The matching task gates, not the change's first open task.** The first may name no scenario
  and would allow the edit silently. Once the branch ticks a task the folder differs, and the
  own-change rule (first open task) applies as before.
- **Only a waiting scenario claims**, not `[keep]`, so a claim never turns a warning into a silent
  allow.
- **The waiting set comes from the merge-base's specs and tasks** (`gate/waiting.rs`), worked out
  only when an open task's `Files:` matches the edited file. A failure to read them propagates, so
  the hook warns and allows the edit, as for any hook failure.
- **The approval check applies to the claiming change**, as to any gating change (ADAPT-123): one
  edited on the default branch after its approval holds its files until approved again. Its
  refusal already names the change and the command, so it gets no other wording.
- **The refusal always names the change**, also with one open change, since the branch never
  touched it.

## Risks / Trade-offs

- [An unrelated fix in a waiting change's files is blocked] → the refusal names the way out, its
  own change. Narrow `Files:` lines keep this rare.
- [A change merged and never built, or built with its box left unticked, holds its files for
  every branch] → build or archive it, or mark the scenario `[keep]`.
- [A branch implementing a later task alone, but editing files of an earlier group too] → it
  needs that earlier task's red run, the first matching one, as tasks build in order.
