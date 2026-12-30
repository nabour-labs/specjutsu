## Context

`Git` runs every command with the project's folder as its current directory and the environment
`sj` has. Git resolves a relative `GIT_DIR` or `GIT_WORK_TREE` against that directory, not
against the folder the hook started in. `main` already removes a `GIT_DIR` that only repeats what
git finds by itself, but only when `GIT_WORK_TREE` is unset.

## Goals / Non-Goals

**Goals:**
- A hook run with `--root` judges the same files whether git names the repository by a relative or
  an absolute path.

**Non-Goals:**
- A relative `GIT_DIR` with `GIT_WORK_TREE` unset. Git takes the folder it runs in for the top of
  that work tree, so an absolute `GIT_DIR` alone would swap today's `hook error` warning for a
  silent pass, and a work tree can't be assumed for it (it may be bare, or `sj` may start inside
  it). It stays as it is.
- A hook that changes folder before it runs `sj`. `sj` then starts in another folder than the one
  the values are relative to, and can't recover it. The values stay as they are, so such a hook
  behaves as today. The docs say to use `--root` instead.
- A work tree with no `.git` that names its git directory (`--git-dir` apart from the work tree).
  Nothing shows that `sj` started at its top, so the values stay as they are.
- `GIT_INDEX_FILE` and the object variables. Git reads a relative index path against the top of
  the work tree, which the two absolute values now fix.

## Decisions

- At startup, after the `GIT_DIR` removal and before any thread, when `GIT_WORK_TREE` is set, make
  it and `GIT_DIR` absolute by joining each to the current directory, but only when git run without
  them in the joined work tree finds that git directory with that folder as its top, the test the
  `GIT_DIR` removal already uses.
  - Rejected: always joining them. A hook that runs `cd .. && sj ... --root "$top"` passes today,
    because git reads `.` in `--root`, and would then pass a commit it now holds (LOOP-241).
  - Rejected: joining only when `--root` is relative. It breaks `cd .. && sj ... --root b`, and
    startup would have to read the arguments. An empty value is left for git to refuse.
  - Rejected: `canonicalize`, which on Windows yields `\\?\` paths git can't read, and fails on a
    path that does not exist.
  - Rejected: running git from the start folder with `-C`, which would change how every caller
    names paths.

## Risks / Trade-offs

- [A work tree below its git directory's folder, and a hook that changes to that folder: the test
  passes there, and the values are read against the wrong folder] -> Needs `--work-tree` with `.git`
  above the work tree and a hook that leaves it; `--root` without `cd` is the documented form.
