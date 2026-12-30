## Context

`sj trace --write-baseline` renders `Baseline::from_report` over the whole repository and
replaces the file. `sj import speckit` writes finished features to `specs/` and unfinished
ones to `changes/`.

## Goals / Non-Goals

**Goals:** accept the debt an import brings in, in the import's own commit.

**Non-Goals:** changing what the gate accepts; a flag on `sj migrate`.

## Decisions

- **Entries are finished features' gaps plus all orphans** (the user's choice). Rejected:
  unfinished features' gaps too, which leaves a stale line for each test added later; the
  whole repository, which accepts debt the import did not bring.
- **Merge, never replace** (the user's choice). Rejected: replacing, which drops entries
  accepted earlier.
- **A finished feature's gaps are picked by spec file**, `specs/<name>/spec.md`, from the
  trace report built after writing. Rejected: reading IDs back out of the plan's text.
- **The baseline, tests and shared specs are read before anything is written**, so a failure
  leaves the repository as it was. Otherwise a retry would need `--force`.
- **A re-import is refused** (the user's choice). Rejected: allowing it with a warning in
  the docs. It is detected by either spec path the feature could already have.
- **The new lines print before the summary**, which stays the last thing in the output
  (IMP-001).

## Risks / Trade-offs

- [Before `sj adopt` no suite is configured as the project has it, so tests may not link and
  tested scenarios get `gap` lines] -> the docs run `sj adopt` first; `sj trace` reports
  such lines as stale.
- [The gate still fails `untested` for finished features] -> said in the docs; follow-up.
