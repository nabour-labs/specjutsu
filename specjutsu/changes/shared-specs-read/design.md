## Context

The user chose, on 2026-12-23: one shared contract that several repos implement; ownership by
capability, with a per-scenario override (a later change); a shared change merges in the spec repo
first and stays pending until every owner proves it; the spec repo checks proofs by reading
checkouts (a later change); and a submodule beside the repo's own specs.

`sj` loads scenarios from one root through `spec::load_scenarios`. The gate reads base specs from
`git ls-tree` of the parent, which lists a submodule as a commit, not as files.

## Goals / Non-Goals

**Goals:** a code repo traces, gates and works on the shared scenarios it owns, and a moved pin
demands proof of exactly what it brings.

**Non-Goals:** the per-scenario override; archiving across repos; OpenSpec's `store:` line,
worksets and references; cloning or fetching; more than one shared folder; nested submodules.

## Decisions

- **One `[shared]` table**, not a list. The case is one contract; a list can be added later without
  breaking the table. Rejected: `[[shared]]` now, which needs ordering and clash rules with no user.
- **One loader** returns local and owned shared scenarios, each marked shared or local, so every
  command sees the same set. Commands that write use the local root only. Rejected: teaching each
  command about the shared folder.
- **Base shared specs come from git in the submodule** at the commit `git ls-tree <merge-base>`
  records. Check that `<path>/.git` exists first: git run in an empty submodule folder answers for
  the parent repo. Rejected: a copy of the specs committed in the parent, which drifts.
- **Ownership is judged with head's config on both sides**, so listing a new capability doesn't
  make its existing scenarios new; they become `green:linked` as their tests arrive.
- **Every new owned scenario needs proof when the pin moves**, as every new local one does today.
  A repo can't move the pin and take one pending change at a time. Rejected: a per-repo list of
  deferred scenarios, which hides unproven behaviour.
- **The base run and the test-drift replay get head's shared folder**, as they get head's test files,
  so a test that reads a contract fixture can't fail merely because the folder is empty. It is a
  plain copy of the files, never a symlink or junction, so Windows behaves like the other systems
  and nothing in the temporary checkout can write back to the submodule.
- **The pin move, the shared folder and `.gitmodules` (with `[shared]`) are not implementation
  files.** Another submodule's own commit still is.
- **The base path comes from the merge base's `[shared]` table**, as GATE-044 does for a moved
  `spec_root`. Rejected: head's path, which lets a rename hide every reworded scenario.
- **The spec root and the shared folder can't overlap**: the spec root in effect (set, default or
  `--spec-root`) can't be `shared.path` or under it, and `shared.path` can't be or lie under its
  `specs/` or `changes/`, compared ignoring case. It is a config error, because every command that
  writes to the spec root would write into the shared folder. A submodule elsewhere under the spec
  root, such as `specjutsu/contract`, is never written to and stays allowed. Rejected: skipping the
  write in each command, which each new command could forget.
- **A shared scenario without an ID follows the local rule**: new ones fail, existing ones are
  counted. The fix is in the shared repo, so the repo keeps its old pin until then.
- **Every `sj` command takes the top of the work tree as git does.** With `GIT_DIR` set and no
  `GIT_WORK_TREE`, `sj` asks git, with `git rev-parse --show-toplevel` run once where it
  started: the answer is the git directory's `core.worktree`, which every submodule sets, or else
  that folder, whatever `.git` is at or above it. It is that folder too when git has no answer, as
  for a bare repository. Git commands in that tree get `GIT_DIR` and `GIT_WORK_TREE`, on the
  command alone, so test runners see the environment they did before and a replayed test can't
  write the user's work tree. A
  folder outside the tree, or below it with its own `.git`, such as a temporary checkout or the
  shared submodule, is read as its own repository. It gets the hook's index only when that is an
  absolute path to a file in its git directory, so a hook that left the top still sees a
  `commit -a` or partial commit, or when there is no `GIT_DIR` and `sj` started in that
  repository. Rejected: telling each `.git` layout apart, which kept missing cases, reading
  `core.worktree` here, since git has its own rules for when it counts, and setting
  `GIT_WORK_TREE` process-wide.

## Risks / Trade-offs

- [In a linked worktree, also one of a submodule or a bare repository, git ignores `core.worktree`
  and takes the folder a hook runs `sj` from as the top. A hook that runs `cd <subfolder>` and no
  `--root` can then pass an unproven commit or fail a docs-only push, as `main` does] -> accepted; a
  git hook runs `sj` from the top of the work tree.

- [A branch drops a capability or the whole table to shed its obligations] -> its tests stop
  mapping or become orphans, and the config change shows in review.
- [A checkout behind the recorded pin gives a different local result than CI] -> CI checks out the
  pin; the README says to run `git submodule update`.
- [CI that doesn't check out submodules] -> exit 2 with the command, never a pass.
- [A large shared repo] -> base files are read in one batch, as local ones are.
- [`sj gate --root ..` run from a subfolder under `GIT_DIR` alone, with no `core.worktree` and
  another repository's `.git` at the top, can pass a push that `main` refuses, since the root is
  outside the folder `sj` started in] -> accepted; a git hook runs `sj` from the top of the work
  tree.
