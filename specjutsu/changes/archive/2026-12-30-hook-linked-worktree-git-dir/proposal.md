## Why

In a linked worktree git gives a hook `GIT_DIR` and no `GIT_WORK_TREE`, and then takes the folder
git runs in for the top of the work tree. `sj` runs git in the project's root, so for a project in
a subfolder it judges the wrong paths. The commit hook refuses unchanged scenarios for want of a red
run; a hand-written hook with `--root <dir>` passes source commits unchecked when `sources` is
anchored to the project folder, such as `src/**`; and a `pre-push` gate can't read shared specs.

## What Changes

- Every command ignores `GIT_DIR` when all of these hold: `GIT_WORK_TREE` is unset, `sj` starts at
  the top of a work tree, and git finds that same git directory there without `GIT_DIR`.
- The manual and README keep the `unset GIT_DIR` workaround only for a hook that changes folder
  before it runs `sj`.

## Capabilities

### Modified Capabilities

- `adapters`: how `sj` reads the repository when a git hook runs it.

## Impact

`crates/sj-core/src/git.rs`, `crates/sj-cli/src/main.rs`, tests, `README.md`, `site/manual.html`,
`CHANGELOG.md`.
