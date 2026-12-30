# Tasks

## 1. Read relative git paths from the start folder
Files: crates/sj-core/src/git.rs, crates/sj-cli/src/main.rs, crates/sj-cli/tests/it/**, README.md, site/manual.html, CHANGELOG.md
- [ ] 1.1 Make a relative `GIT_DIR` and `GIT_WORK_TREE` absolute at startup (ADAPT-146, ADAPT-147)
- [ ] 1.2 In the README and manual, say that a hook for a subfolder project should use `--root` rather than change folder when git names the work tree, and add the changelog entry (no-scenario: docs)
