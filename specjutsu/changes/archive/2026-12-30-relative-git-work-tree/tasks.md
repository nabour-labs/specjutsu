# Tasks

## 1. Read relative git paths from the start folder
Files: crates/sj-core/src/git.rs, crates/sj-cli/src/main.rs, crates/sj-cli/tests/it/**, README.md, site/manual.html, CHANGELOG.md
- [x] 1.1 Make a relative `GIT_DIR` and `GIT_WORK_TREE` absolute at startup (ADAPT-146..148), and in `shared_worktree.rs` correct the file header and the comment on `GIT_WORK_TREE=.` and `GIT_DIR` alone, running the `GIT_WORK_TREE=.` state for subfolder projects too, and correct the comment on relative paths and the shared submodule
- [x] 1.2 In `README.md` and `site/manual.html`, correct the `unset GIT_DIR` advice for a hook that changes folder (not enough when `GIT_WORK_TREE` is set: use `--root`), correct the Unreleased `CHANGELOG.md` entry that says the same, and add this fix's entry (no-scenario: docs)
