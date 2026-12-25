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
- **In the project's own repository `sj` runs git as before; in any other, without a hook's
  variables.** Git for the project gets the folder `sj` runs it in and the environment `sj` has,
  with nothing rewritten or looked up. Only two other places are read, each through its own
  constructor. `Git::submodule`, the shared submodule, drops the variables that name a repository,
  work tree, index or object store. `Git::checkout`, a temporary checkout, drops the ones that name
  a repository, work tree or index, and keeps the rest, since its objects are the project's and a
  `pre-receive` hook's quarantine still applies; `git worktree add` and `remove`, which write a
  checkout's index, drop `GIT_INDEX_FILE`. Test runners see the environment they did before.
  Rejected: working out in `sj` which work tree a hook means, from the `.git` folders and
  `core.worktree` or by asking git where the hook started, and setting `GIT_DIR` and
  `GIT_WORK_TREE` to match. Each version got some layout wrong that was right before, passing an
  unproven commit or push, the last one also hashing files beside the repository into its object
  database.

## Risks / Trade-offs

- [A branch drops a capability or the whole table to shed its obligations] -> its tests stop
  mapping or become orphans, and the config change shows in review.
- [A checkout behind the recorded pin gives a different local result than CI] -> CI checks out the
  pin; the README says to run `git submodule update`.
- [CI that doesn't check out submodules] -> exit 2 with the command, never a pass.
- [A large shared repo] -> base files are read in one batch, as local ones are.
- [Git gives a hook `GIT_DIR` in a linked worktree, and with `git --git-dir`. Without a
  `core.worktree`, git then takes the folder it runs in, `--root` or else the current folder, for
  the top of the work tree. For any folder but the top, `sj gate` and the git hooks judge the
  wrong paths and can pass an unproven commit or push, with or without a `[shared]` table, as they
  did before this change] -> accepted; such a hook runs `unset GIT_DIR` first, or `sj` at the top
  with no `--root`. A submodule sets `core.worktree`, so its own hooks are right from anywhere.
- [So a project in a subfolder can't read its shared folder from a linked worktree's hooks: git
  finds no submodule at the folder it takes for the top] -> where `sj` gets as far as reading it,
  as `sj gate` and the commit hook run at the top with no `--root` do, it fails closed and names
  `shared.path`: the gate exits 2, and the commit hook judges as when the submodule isn't checked
  out. Also accepted; `unset GIT_DIR` reads it.
