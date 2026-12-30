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
  the values are relative to, and can't recover it. The docs say to use `--root` instead.
- `GIT_INDEX_FILE` and the object variables. Git reads a relative index path against the top of
  the work tree, which the two absolute values now fix.

## Decisions

- At startup, after the `GIT_DIR` removal and before any thread, when `GIT_WORK_TREE` is set, make
  it and `GIT_DIR` absolute by joining each to the current directory. An empty value is left for git to refuse.
  - Rejected: `canonicalize`, which on Windows yields `\\?\` paths git can't read, and fails on a
    path that does not exist.
  - Rejected: running git from the start folder with `-C`, which would change how every caller
    names paths.

## Risks / Trade-offs

- [`sj` started by hand in one folder with `--root` elsewhere and relative variables now reads them
  as `git` run in the start folder would] -> That is what git does with them; no hook starts so.
