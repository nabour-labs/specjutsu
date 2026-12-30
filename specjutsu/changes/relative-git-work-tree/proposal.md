## Why

`git --work-tree=<dir> commit`, or a commit with `GIT_WORK_TREE` set, gives a hook a relative
`GIT_WORK_TREE=.`, and in a main checkout a relative `GIT_DIR=.git` too. Both are relative to the
top of the work tree, where git starts the hook, but `sj` runs git in the project's folder. In a
hook that runs `sj hook git commit-msg --root app`, a relative `GIT_DIR=.git` isn't found from
`app`: `sj` warns `hook error` and lets the commit through, source with no red run included. Where
`GIT_DIR` is absolute (`--git-dir` given, or a linked worktree), git takes `app` for the top of the
work tree and reports paths from the repository's top under it. A project with `sources` then
commits unproven source with no warning, and files outside the project are judged as its own.

## What Changes

- With `GIT_WORK_TREE` set, and the folder `sj` starts in shown to be where the two values point
  (git finds the same git directory there by itself), `sj` reads a relative `GIT_DIR` and
  `GIT_WORK_TREE` against that folder, so every git it runs, in any folder, reads the repository and
  work tree the hook named.

## Capabilities

### Modified Capabilities

- `adapters`: a new requirement for relative `GIT_DIR` and `GIT_WORK_TREE`.

## Impact

`crates/sj-core/src/git.rs` and `crates/sj-cli/src/main.rs`. Test commands `sj` runs inherit the
absolute values. README, the manual and the changelog.
