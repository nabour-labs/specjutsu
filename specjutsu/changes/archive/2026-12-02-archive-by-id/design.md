## Context

`archive::merge` compares `"<ID> <name>"` strings. Only `sj spec archive` runs it. `[keep]` is
written out on purpose: the gate reads it from `specs/` when a change is archived inside its own
pull request, which is the convention.

## Goals / Non-Goals

**Goals:** a reworded title archives; archive's refusals appear in validate and verify; `[keep]`
stays out of `specs/` without losing its proof in the pull request.

**Non-Goals:** the red-on-base rule for reworded scenarios, `removed-test`, a warning for
unarchived changes, and removing `[keep]` from specs archived earlier (see Risks).

## Decisions

1. **Match by ID; no scenario-level RENAMED section.** The ID is already the identity everywhere
   else, and a section would be one more thing to write. Consequence: archive accepts some deltas
   `openspec archive` refuses.
2. **Without an ID, match by name.** SPEC-045 promises a warning and exit 0 for a copy that gains
   an ID. Without this rule the dry run would turn that warning into an error.
3. **SPEC-047 becomes an error.** A different ID drops the original's ID. Archive already refuses
   it, so validate exiting 0 is the defect this change is about.
4. **One dry run, per change, against `specs/` on disk.** `validate` and `verify` share one
   function in `archive.rs`. Rejected: calling `archive::plan`, which also refuses open tasks and
   an existing archive folder. Validate skips delta files with another error, so a missing
   requirement is not reported twice.
5. **The gate reads `[keep]` from newly archived changes.** For archive folders absent from the
   merge-base, a keep scenario whose name and steps equal the `specs/` copy gets its marker back
   in the head fingerprint and the keep set. Classification is then the same before and after
   archiving. Rejected: leaving the marker in `specs/` (the complaint), and accepting
   green-on-base for every archived scenario (real work could skip red).
6. **Dropping `[keep]` alone is unchanged; adding it is still modified (GATE-077).** Otherwise
   cleaning up a spec, or archiving over a marked copy, would demand an impossible red run.

## Risks / Trade-offs

- [CI gates with the pinned sj 0.6.1, which has none of this. If the new binary archives this
  change, SPEC-044 and GATE-077 lose their markers and 0.6.1 calls them modified and asks for a
  red run] -> Archive this change with the released 0.6.1 `sj`, which keeps the markers. No
  scenario here is retitled, so 0.6.1 can merge it.
- [This repository's specs keep their existing `[keep]` markers] -> Clean them up in a separate
  change after the CI pin moves to a release with GATE-078.
- [Other projects must upgrade the CI gate together with the local `sj`] -> The changelog says so.
- [A change that was valid but not archivable now fails validate] -> Intended.
