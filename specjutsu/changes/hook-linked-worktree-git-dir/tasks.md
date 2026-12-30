# Tasks

## 1. Read the repository as outside the hook
Files: crates/sj-core/src/git.rs, crates/sj-cli/src/main.rs, crates/sj-cli/tests/it/**, README.md, site/manual.html, CHANGELOG.md
- [ ] 1.1 Ignore a discoverable `GIT_DIR` (ADAPT-142..145), and in `shared_worktree.rs` correct the comments on `unset GIT_DIR` and add the linked worktree with a subfolder project to `LAYOUTS`
- [ ] 1.2 In the README and manual, narrow the `unset GIT_DIR` workaround to a hook that changes folder, remove the shared-specs exception, and add the changelog entry (no-scenario: docs)
