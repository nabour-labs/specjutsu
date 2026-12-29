## Context

`ledger::steps` (#288) turns a scenario's records into one step per run ID and tree, each with the
scenario's latest result: the worst of its tests' current results. Watch reads the ledger
incrementally and keeps only the last record's result and a counter per ID.

## Goals / Non-Goals

**Goals:** watch's test lines and stuck warning judge each run as a whole and agree with
`sj status`.

**Non-Goals:** reading `sj ids rebase` renumber lines. Watch ignores them today, so a scenario
renumbered in the ledger starts a new history under its new ID, and only records written after
the renumber count, restart or not. The requirement and the docs say so.

## Decisions

- **A line shows the scenario's result after the run**, carried failures included, so a partial
  run (`--affected`, a package) that skips the failing test still prints `failed`. Rejected: the
  worst of only this run's records, which would print `passed` while `sj status` says failed.
- **Watch keeps each ID's records and calls `ledger::steps`** for the IDs a poll's new records
  name. Rejected: `ledger::load` on each poll, which rereads the whole file; and a second
  accumulator in `ledger.rs`, which would duplicate the rule.
- **Scenarios named by the same records of a run share a line** when their result and previous
  result match, as a shared test's record does today. Rejected: one line per ID, which splits those; and one line per result, which would put
  every passing ID of a whole run on one line.
- **The stuck line is printed by the run that brings the count to exactly `stuck_after`**, so no
  reported flag is kept, and a streak complete at the baseline never prints.
- **A shorter ledger clears the kept records**, as watch already rereads it from the start;
  keeping them would count reread runs twice.
- **`sj gate`'s base and head records count as two runs**, as `ledger::steps` splits them.

## Risks / Trade-offs

- [A poll reads a run's records half written] -> `append` writes a run at once, so this needs a
  read during that write; the run would then print a line for each half, and the stuck line
  twice if that run completes a streak. The result is right after the second.
- [Watch holds every record in memory] -> the same records `sj status` loads.
