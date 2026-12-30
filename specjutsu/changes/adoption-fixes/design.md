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
- Keeping an ID for a scenario whose steps were reworded in the Spec Kit source.
- Printing the import's closing hint from `sj migrate`, whose output has its own `next:` lines.
- Re-recording the two guides on an unreleased binary. They keep their v0.11.0 run and gain a
  note on what the next release does.

## Decisions

1. **`uncovered` uses the same list as `sj spec check`, through a shared function.** The part of
   `authoring::check` that works out which scenarios no task names is moved into a function the
   gate calls for each open change, so `check`, `verify` and the gate agree, `[keep]` handling
   included. The gate does not call `check` itself: that reads every Markdown file of the change
   and all of `specs/`, and one unreadable note would turn into a gate error. Rejected: a second
   implementation in `gate.rs`.
2. **It covers changes already on base.** `unarchived` skips a change that was finished on base,
   so only the branch that finishes it is told. The same rule here would leave the hole open: the
   changes that matter are the ones already on `main`. The cost is that a repository can start
   failing on upgrade; `[gate] uncovered = "warn"` and the fix line are the way out. Rejected: fail
   only for changes the branch adds.
3. **A change with no task is skipped.** A proposal with specs and no `tasks.md` yet is a normal
   intermediate state.
4. **Warn in `advisory` or with the setting**, exactly as `unarchived` does (GATE-195), so the two
   keys of `[gate]` read the same way.
5. **The line names the change:** `uncovered <ID> (<change>)`. The gate keys fix lines by message,
   and two open changes can leave the same ID uncovered, so the change is part of the message.
   `sj verify` keeps its own `uncovered <ID>` line.
6. **"Already imported" is decided by the converted files,** not by a marker file:
   `specs/<name>/spec.md`, `changes/<name>/` or `changes/archive/<date>-<name>/`. That holds after
   `sj spec archive` moved the change, and for projects imported with older versions. Rejected: a
   manifest written by the import, which older imports don't have.
7. **"Changed since" compares the feature's `spec.md` with `speckit-spec.txt`,** the whole-file copy
   the import keeps in the change folder (IMP-023). A missing copy counts as changed, so migrate
   never deletes a source it can't show was converted. The import only reports it; migrate, which
   deletes the source, refuses.
8. **`--force` keeps IDs by the scenario's steps,** read from the converted spec before it is
   overwritten: the open change's delta if the folder exists, else `specs/<name>/spec.md`. The
   `US<N>.<M>` in the name is a position, so matching on it would hand an ID to another behaviour
   when an item is inserted or removed. Rejected: matching by name or position. A reworded step
   gets a new ID, and its old test shows up as an orphan in `sj trace`, which is visible.
9. **`--force` after a feature moved stays as it is.** An open import that was archived since, or
   whose Spec Kit tasks were all ticked since, is written to the other location while the first
   copy stays. The README already warns about this. With the skip in place nobody needs `--force`
   to add a feature, so this change does not take that case on.
10. **Migrate removes the sources of features imported earlier,** when their `spec.md` is unchanged
    since. `sj migrate --undo` restores them. Rejected: leaving them, which would leave
    `specs/NNN-*/` behind after "remove Spec Kit".
11. **A differing `principles.md` doesn't stop the migration.** Editing `principles.md` after an
    import is normal. The constitution is removed with `.specify/`, the `note` line says it was not
    converted, and `--undo` or git brings it back. Rejected: refusing, which would block every
    project that amended its principles.
12. **The OpenSpec wording is chosen by `spec_root = "openspec"` in `specjutsu.toml`,** the line
    `sj adopt` writes when it finds that folder. Projects from before `specjutsu/` became the
    default have an `openspec/` folder and no such line; they never used the OpenSpec CLI through
    `sj adopt`, and they keep today's fix line. The existing tests for GATE-194, GATE-195, LOOP-226
    and LOOP-229 use that default and stay as they are. Rejected: the folder's name alone, which
    changes those projects' output, and looking for the `openspec` binary, which makes CI output
    depend on what is installed.
13. **The `unidentified` fix line is the same for own and shared specs.** It says to give the
    scenario an ID and that `sj ids --write` does it for the project's own specs, which is true in
    both cases, so the gate needs no extra field to tell them apart.
14. **MIG-005 keeps its behaviour and changes its example.** Its old cause, a target path that
    exists, no longer fails. The reworded scenario uses a cause that still does (IMP-039), so it is
    marked `[keep]`. Its test runs `sj migrate --from speckit --write` and checks both `.specify/`
    and `specs/` (P12).
15. **The test `imp_001_existing_targets_need_force` is rewritten, not deleted.** It asserts the
    refusal that goes away. Task 3.1 turns it into the IMP-041 test. If the audit reports it as
    weakened or removed, the commit carries a `Specjutsu-Allow:` trailer naming this decision.

## Principles

- **P2 (Windows file behaviour has a scenario).** Migrate now removes the source folders of
  features imported earlier. It does so with the code that already removes the folders it imports
  in the same run, and no new locking, renaming or deleting code is added, so the change adds no
  Windows scenario. The review of task 4.1 checks that no new removal path was written.

## What the change makes wrong elsewhere (P6)

Searched `README.md`, `site/`, `docs/`, `.claude/skills/`, `crates/sj-adapters/` and the specs for
`uncovered`, `already exist`, `would overwrite`, `once the final review approves`, `unidentified`,
`[gate] unarchived`, `--force` and `imported again`:

- `README.md`: the gate's failure list and the `[gate]` section (near 1098 and 1112); the
  `unidentified` paragraphs (885, 1758); the import section: "exits 2 if a target exists; --force
  overwrites" (3929), "remove that import before importing again" (near 3994), "gets none unless
  it is imported again" (4043, now needs `--force`), "An import target that already exists"
  (4099); and "Adopting a repo that already has OpenSpec specs" (near 4250), which needs the rule
  that tasks name scenario IDs. Task 5.1.
- `site/manual.html`: the gate's failure table (736, 754), the `[gate]` setting text (524) and the
  `sj import speckit` section, which repeats the README's three import sentences. Task 5.1.
- `crates/sj-cli/src/main.rs:600`: the help text of `--force`, "Overwrite targets that already
  exist". Task 3.1.
- `site/guides/spec-kit.html`: "What is still rough" shows the import refusal and the migrate
  refusal that go away, "It is an alternative to step 3, not a follow-up: once the import is done
  it refuses" becomes false, and steps 4 and 9 describe the warning.
  `site/guides/openspec.html`: step 3, step 7's sentence on the fix line, step 10 and the rough
  section, where "so it needs no such edit" becomes false for a change proposed on its own branch.
  Both get a dated note; the recorded v0.11.0 output stays. Task 5.2.
- `.claude/skills/sj-finish/SKILL.md:69` and `sj-apply` name `[gate] unarchived = "warn"` only;
  they are about archiving and stay. No skill text becomes wrong.
- `docs/migration-readiness.md` describes `unidentified` without a fix line; it is a dated report
  and stays.
- Existing scenarios: GATE-194..197 and LOOP-226..229 keep their fix line, as decision 12 says;
  both requirements are MODIFIED to add the exception. CONF-091's third case (`[gate] archive`)
  still fails. IMP-025, IMP-026, IMP-027 and IMP-039 refuse for a source file in the way, not for
  an earlier import; unchanged.

## Risks / Trade-offs

- A repository with an open change on its default branch whose tasks name no IDs fails the gate
  after upgrading, on every pull request. The failure names each ID and the file to edit, the
  changelog marks it as breaking, and one config line turns it into a warning.
- A large Spec Kit import with many unfinished features produces many `uncovered` lines at once.
  The import's closing hint says so before the first gate run.
- This repository's own gate runs the pinned released `sj` in CI, so the new rule does not judge
  this pull request.
