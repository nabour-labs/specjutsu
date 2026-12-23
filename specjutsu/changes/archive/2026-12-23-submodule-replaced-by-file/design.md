## Context

Two places lay files over a temporary checkout. `run_on_base` (red-on-base) uses `create_dir_all` and
`fs::copy`. `copy_working_tree` (the test-drift replay) first makes each folder above the file a real
one and removes what is at the path, without following a link.

## Goals / Non-Goals

- Goal: the base run holds the branch's test and support files whatever the base has at their paths.
- Goal: laying them writes nothing outside the checkout.
- Non-goal: which files are laid over the base. A path that is a submodule or a folder on the branch
  isn't a file, so nothing is laid there and the base keeps its own file, as before.
- Non-goal: a branch's file that is itself a symbolic link. Its target's content is copied, as before.
- Non-goal: `sj audit` and `sj verify`. They lay no checkout, and both are right on these branches.

## Decisions

1. **Both places share one helper that clears the way for a file.** The part of `copy_working_tree`
   that makes real folders above a path and removes the entry at it becomes a function that
   `run_on_base` calls too, before its copy. Rejected: removing an empty folder in `run_on_base` when
   the base has a submodule there, which leaves the other three cases broken.
2. **What the base has at the path is removed, with everything in it.** The branch has a file there,
   so nothing below that path exists on the branch. The checkout is a temporary one the gate made.
3. **The replay needs no change.** After `copy_working_tree` it restores the test commit's files with
   `git checkout <commit> -- <paths>`, and git replaces a folder or a link itself.

## Principles

- **P2 (Windows file behaviour has a scenario).** No scenario covers a file that another process
  holds open. The entries removed are in a checkout the gate has just made in a new temporary folder,
  before anything runs in it. A file the base has is now deleted and
  written again where it was overwritten before, so nothing can hold its delete pending either; the
  replay's `copy_working_tree` has always done the same. GATE-221 to GATE-223 run on Windows too; GATE-224 needs a symbolic
  link and runs on Unix, as GATE-160's test does.

## Risks / Trade-offs

- A base run where the branch's file now replaces a folder that other base tests read can fail in
  those tests. Only the target tests' results count, and that is the branch's own state.
