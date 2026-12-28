## Context

`ledger::report` walks the records in file order and sets `latest = r.result` for every ID of
every record. `BaseSource`'s proof (`Ledger::why_unproven_on_base`) walks the same records, so
a passing record from a run that also failed counts as a later pass.

## Goals / Non-Goals

**Goals:** a failing linked test is never reported as passed; a renamed or deleted test does not
keep a scenario red for good.

**Non-Goals:** recording evidence for a workspace build failure (still none); scanning the tests
from the ledger reader. `sj watch`
stays per record: it is a feed of results as they are written, and the loop spec defines its
`(was …)` and stuck lines that way. Its stuck warning can miss a scenario with one failing and one
passing test; that is a follow-up.

## Decisions

- **Per test, reset by a whole run** (user's choice). Rejected: the newest run only, which a
  later package run can use to hide a red; the newest record per test with no reset, which
  stays red for good after a rename or delete.
- **`whole` on the record**, a list of IDs, absent for all. Rejected: a `partial` flag, because
  `sj test AUTH-008` runs a test shared with AUTH-007 and is whole for one and not the other.
  Rejected: scanning the source to drop vanished tests, which puts a test scan in every
  `sj ledger` and can't match cargo module paths to files reliably.
- **A run is whole when it passed and lost no result**: the runner exited successfully, or every
  selected test reported. A crashed binary fails both. A test compiled out on this platform,
  which never reports, passes the first; a filter that also matches an unrelated failing test
  passes the second. Rejected: either condition alone. A failing run has nothing to clear that
  matters: the scenario is red anyway.
- **`TestRun` carries `whole`**, set by `run_tests_limited`, so `records_for` needs no new
  argument. `sj test --json` skips it, as it does `selected`.
- **One history per scenario.** `ledger.rs` folds records into one step per (run, tree): whether
  the run had a red record, and the scenario's result after it. `report` and
  `why_unproven_on_base` both use it. Grouping includes the tree because `sj gate` appends its
  base and head records under one run ID.
- **Records written before this** count as whole, which for them is "the newest run".
- **The counterexample** stays that of the last red record in file order.
- `proven` stays history: a scenario proven once and failing now prints `proven … latest
  failed`, and `status` counts it red, as today.

## Unchanged text

- LOOP's "only a green latest run" (unchanged and implemented scenarios) and "whose latest run
  passed" (the gate hint) stay. Both mean the scenario's latest result, which the ledger spec now
  defines; rewording them would copy both requirements and their scenarios.
- `why_unproven_on_base` using the per-run history has no scenario of its own: it differs only
  for red at one tree, a mixed run at a second and a pass back at the first.

## Risks / Trade-offs

- Two Cargo test binaries with the same test path share one key. One run takes the worst of
  them; a later partial run of one can replace the other's result.
- A partial or failing run can leave a `build-failed` or renamed entry red. A passing
  `sj test <ID>` clears it.
- "Every selected test reported" is judged by function name for Cargo, so a crashed test can be
  hidden when a same-named test in another binary reports.
- An older `sj` ignores `whole` and reads records as before.
