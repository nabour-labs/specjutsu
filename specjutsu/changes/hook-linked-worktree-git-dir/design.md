## Context

`Git::new(root)` runs git in the project's root and keeps the hook's variables. With `GIT_DIR`
alone, that root becomes the top of the work tree. The installed hook passes no `--root`, but
judges each staged file in the project that holds it, so it has the same fault there.

## Goals / Non-Goals

**Goals:** a hook that starts `sj` at the top of a linked worktree, with or without `--root`, gets the
same verdict as outside the hook.

**Non-Goals:** a hook that changes folder before it runs `sj`, which still needs `unset GIT_DIR`;
changing what any other `GIT_DIR` means.

## Decisions

- **Remove `GIT_DIR` once, at startup**, when git run without it in the starting folder finds the
  same git directory and an empty `--show-prefix`, so that folder is the top. Git starts hooks at
  the top. Git directories are compared as canonical paths, a relative `GIT_DIR` resolved from the
  starting folder. Rejected: handling it in each git call, which every new call
  would have to remember; only in `sj hook git`, which leaves a `pre-push` `sj gate` wrong.
- **This narrows the decision in `shared-specs-read`**, which rejected working out a hook's work
  tree and setting `GIT_DIR` and `GIT_WORK_TREE`, because each version passed an unproven commit or
  push in some layout. Here nothing is set. `GIT_DIR` is only removed, and only where git already
  takes the same folder for the top with it and without it: run from the starting folder, both
  give the same repository and work tree. Only runs from another folder change, and they now agree.
- **The root isn't looked at.** A `--root` in another repository is then read as it is outside a
  hook, which is what a main work tree's hook, given no `GIT_DIR`, already does.
- **Keep it otherwise.** A rule that looks from the root alone was tried in plan review and broke
  four `LOOP-241` and `GATE-228` tests in `shared_worktree.rs`, three of them by passing a commit
  held today. Those tests and `ADAPT-145` hold this.
- `GIT_INDEX_FILE` stays, so a partial commit is judged by its own index.

## Risks / Trade-offs

- [One more git process when `GIT_DIR` is set] -> it runs only then.
- [Test runners started by `sj` no longer inherit `GIT_DIR`] -> they then see the repository as
  outside a hook, which is what they expect.
