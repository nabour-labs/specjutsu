## Context

`Git::tree(rev)` lists a commit with `git ls-tree -r` and keeps every entry, with the submodules in a
second set that only `Tree::read` looks at.

## Goals / Non-Goals

- Goal: no reader of a commit takes a submodule for a file.
- Goal: a real file that can't be read is still an error.
- Non-goal: tests inside a checked-out submodule. The scan of the working tree reads whatever is on
  disk, as before.
- Non-goal: a branch that replaces a submodule with a plain file at the same path. The base run copies
  the file onto the empty folder git checks out for the submodule and stops with `Is a directory`.
  That is about writing a checkout, not reading a commit, 0.9.0 does it too, and it needs a scenario
  of its own.

## Decisions

1. **`Tree` holds files only.** `Git::tree` leaves out entries of type `commit`, so `paths()` returns
   no submodule, `read` gives `None` for one and `show` says the tree has no such file. One fix at the
   source covers the gate, the test-drift check, the ID clash check and `sj ids rebase`, and the next
   caller too. Rejected: `scan_listed` taking a reader that returns an `Option`, which leaves every
   other user of `paths()` with a path it can't read.
2. **The test-drift check's list of edits leaves submodules out of the diff.** It has no `Tree`: it
   reads the paths of a `git diff` between two commits. `git diff --raw` gives each side's mode, and
   160000 is a submodule, so each side drops its own: a submodule replaced by a file is a file on one
   side only. That costs no extra git process. Rejected: a `Tree` per commit, which lists the whole
   commit twice for each diff.
3. **Moving a submodule edits no test.** The commit it names holds nothing this repository can read,
   so the check can't tell a test from anything else in it. Absent on both sides, it is no
   `test-edited` warning, and it starts no replay as a support file. The replay couldn't have restored
   it: `git checkout <commit> -- <submodule>` changes the index and no file.

## Risks / Trade-offs

- A project whose tests live in a submodule gets no drift warning when it moves. Until now the gate
  exited 2 there when a suite matched it, so no check that worked is lost for those projects. Where
  only the `tests/` folder rule matched it, a needless replay goes away.
