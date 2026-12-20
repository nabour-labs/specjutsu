## Context

`status::overlaps` compares the `Files:` globs of open changes in different worktrees by prefix.
`sj-orchestrate` holds a feature that an `overlap` line names until the other one merges. Any
`overlap` line therefore costs parallel work, so a line must mean a real risk.

This revises the first proposal, written before the orchestrator had run on real changes.

## Goals / Non-Goals

- Goals: name collisions that the `Files:` lines miss; stop holding features over files that merge
  easily; check a feature before it has a change.
- Non-Goals: predicting conflicts line by line; deciding what to do about an overlap; scenario ID
  clashes, which `sj ids reserve` and `sj ids rebase` handle.

## Decisions

- **The same requirement, not the same capability.** The first proposal made any two changes to
  one capability overlap. In this repository nearly every change touches `skills` or `loop`, so
  features would seldom run in parallel. Two changes that add requirements to one capability meet
  in a text conflict that is settled by keeping both. Two that modify the same requirement undo
  each other, so only that is an overlap. Names are compared exactly, as archive does.
- **Requirements of archived changes count too,** until their branch is merged. That is when the
  next feature is most likely to start.
- **Two changes that add a requirement with the same name** are left out on purpose: archiving the
  second fails unless the text is identical, so nothing is lost silently.
- **Only unlisted changed files.** A changed file that its own change's `Files:` covers is already
  compared through the glob. Printing it again would double every line. A path is matched to a
  glob as `sj watch` does it; only two globs are compared by prefix, as today.
- **A worktree's files belong to the one change it works on.** An open change on the default branch
  shows in every worktree, so being open there isn't enough: the branch must have changed the
  change's own folder. An old archive folder that a branch only edits doesn't count.
- **A worktree that works on several changes is named, not guessed.** On a stacked branch git can't
  say which change a file belongs to, and guessing gave false overlaps in a scratch repository.
  Rejected: measuring from the lower branch's HEAD, which breaks once that branch moves on. The
  orchestrator starts every feature from the default branch, so it doesn't make stacks.
- **The spec folder is left out of changed files.** Archiving edits `specs/<capability>/spec.md`,
  which would bring back the capability overlap by another route.
- **One `changed` line per pair of changes,** with up to three paths and a count. The first draft
  had a line per glob that said which side changed what; the orchestrator only needs the pair, and
  the JSON has every path.
- **What can't be compared is said, in the text and the JSON.** An empty list must not look like a
  clear answer.
- **`shared` is a project setting with no default.** Whether `README.md` merges easily depends on
  the project. Rejected: a built-in `CHANGELOG.md`, which would change today's output unasked.
  Rejected: the name `append_only`, since `README.md` is edited in many places.
- **Shared pairs are still printed.** A setting that hid them would be hard to notice when wrong.
- **`--planned` prints only its own result,** including a line that says there is no overlap. The
  orchestrator asks one question before each start and shouldn't pay for every worktree's status.
- **No `--base`, and no JSON for `--planned`.** The orchestrator starts features from the default
  branch and reads the text, so nothing would use them. Both can be added when something does.
- **No `--planned-capability`.** A capability isn't an overlap any more, and the requirements a
  planned feature will modify aren't known yet.

## Risks / Trade-offs

- A branch merged by squash still differs from the base, so it counts until its worktree is
  removed. The orchestrator removes it right after the merge.
- One `git diff` and one `git ls-files` per worktree are added, only with `--worktrees`.
- Two changes to one capability still meet in a text conflict when the second merges. It is small,
  and `sj-finish` merges the default branch before archiving.
- A change that was already on the default branch gets no changed files until its branch edits the
  change's folder. The orchestrator's features create their change on their own branch.
- A running feature that has no change yet is invisible to sj. The orchestrator still compares
  expected files itself for those.
