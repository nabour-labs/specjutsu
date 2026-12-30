## Context

The findings come from the replay scripts and transcripts in
`specjutsu/changes/archive/2026-12-30-stage-2-positioning/runs/`, run on the released v0.11.0.
Since then PR 317 made `sj spec validate` skip imported Spec Kit tasks listed in
`legacy-tasks.txt`, so an imported change validates while its tasks still name no scenario.
`sj spec check` and `sj verify` still list those scenarios as `uncovered`.

Today the gate proves the scenarios a branch adds or changes. A scenario already on base becomes a
target only when a task that names it is ticked on the branch (`Change::Implemented`, v0.11.0).
A scenario no task names can never become one, so the gate can only warn `gap`.

## Goals / Non-Goals

**Goals:**

- The gate refuses a repository state in which a scenario of an open change can never be enforced.
- A Spec Kit project can import again later without losing IDs, and can migrate after importing.
- Each failure a newcomer meets in the guides carries a fix line that is right for their tool.

**Non-Goals:**

- Failing the gate for an untested scenario whose task is still open. Work in progress stays a
  warning.
- Changing how imported scenarios are titled. The owner chose to leave titles as they are.
- Changing `sj init` to detect packages. The README and home page were corrected instead
  (PRs 319 and 320).
- Keeping IDs for a scenario whose `US<N>.<M>` the user removed from its title.
- Re-recording the two guides on an unreleased binary. They keep their v0.11.0 run and gain a
  note on what the next release does.

## Decisions

1. **`uncovered` reuses `authoring::check`.** The gate calls the same function as `sj spec check`
   and `sj verify` for each open change, so the three agree, `[keep]` handling included.
   Rejected: a second implementation in `gate.rs`.
2. **It covers changes already on base.** `unarchived` skips a change that was finished on base,
   so only the branch that finishes it is told. The same rule here would leave the hole open: the
   changes that matter are the ones already on `main`. The cost is that a repository can start
   failing on upgrade; `[gate] uncovered = "warn"` and the fix line are the way out. Rejected: fail
   only for changes the branch adds, since a branch-added scenario must already be proven.
3. **A change with no task is skipped.** A proposal with specs and no `tasks.md` yet is a normal
   intermediate state, and its scenarios are branch-added, so the gate already wants proof.
4. **Warn in `advisory` or with the setting**, exactly as `unarchived` does (GATE-195), so the two
   keys of `[gate]` read the same way.
5. **"Already imported" is decided by the converted files,** not by a marker file:
   `specs/<name>/spec.md`, `changes/<name>/` or `changes/archive/<date>-<name>/`. That holds after
   `sj spec archive` moved the change, and for projects imported with older versions. Rejected: a
   manifest written by the import, which older imports don't have.
6. **`--force` keeps IDs by the `US<N>.<M>` at the start of the scenario name,** read from the
   feature's converted spec before it is overwritten. The import writes that key itself (IMP-004).
   Rejected: matching by position, which shifts every ID when an item is inserted.
7. **Migrate removes the sources of features imported earlier.** Their converted copy exists, with
   `speckit-spec.txt` holding the whole source spec, and `sj migrate --undo` restores them.
   Rejected: leaving them, which would leave `specs/NNN-*/` behind after "remove Spec Kit".
8. **The OpenSpec wording is chosen by the spec root's folder name,** `openspec`, the value
   `sj adopt` writes when it finds that folder. A project that migrated off the OpenSpec CLI keeps
   the folder, so the line still offers `sj spec archive`. Rejected: looking for the `openspec`
   binary, which makes CI output depend on what is installed.
9. **MIG-005 keeps its behaviour and changes its example.** Its old cause, a target path that
   exists, no longer fails. The reworded scenario uses a cause that still does (IMP-039), so it is
   marked `[keep]`.

## What the change makes wrong elsewhere (P6)

Searched `README.md`, `site/`, `docs/`, `.claude/skills/`, `crates/sj-adapters/` and the specs for
`uncovered`, `already exist`, `would overwrite`, `once the final review approves`, `unidentified`
and `[gate] unarchived`:

- `README.md`: the gate's failure list and the `[gate]` section (lines near 1098 and 1112), the
  `unidentified` paragraphs (885, 1758), the import section's "An import target that already
  exists" sentence (4099). Task 5.1.
- `site/manual.html`: the gate's failure table (736, 754), the `[gate]` setting text (524) and the
  import section. Task 5.1.
- `site/guides/spec-kit.html`: "What is still rough" shows the refusal and the migrate refusal
  that go away, and step 4 and step 9 describe the warning. `site/guides/openspec.html`: step 3,
  step 7's sentence on the fix line, step 10 and the rough section. Both get a dated note; the
  recorded v0.11.0 output stays. Task 5.2.
- `.claude/skills/sj-finish/SKILL.md:69` names `[gate] unarchived = "warn"` only; it is about
  archiving and stays.
- `docs/migration-readiness.md` describes `unidentified` without a fix line; it is a dated report
  and stays.
- Existing scenarios: GATE-194 and GATE-195 pin the `unarchived` fix line for a spec root that is
  not `openspec`; unchanged. CONF-091's third case (`[gate] archive`) still fails. IMP-025, IMP-026,
  IMP-027 and IMP-039 refuse for a source file in the way, not for an earlier import; unchanged.

## Risks / Trade-offs

- A repository with an open change on its default branch whose tasks name no IDs fails the gate
  after upgrading, on every pull request. The failure names each ID and the file to edit, the
  changelog marks it as breaking, and one config line turns it into a warning.
- A large Spec Kit import with many unfinished features produces many `uncovered` lines at once.
  The import's closing hint says so before the first gate run.
- This repository's own gate runs the pinned released `sj` in CI, so the new rule does not judge
  this pull request.
