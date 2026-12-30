# Tasks

## 1. Hook
Files: crates/sj-core/src/hook.rs, crates/sj-core/src/agent_loop/next.rs, crates/sj-core/src/gate.rs, crates/sj-core/src/gate/waiting.rs, crates/sj-cli/tests/it/hook_branch_change.rs

- [x] 1.1 A waiting change's `Files:` line gates an edit on another branch (ADAPT-133..137, ADAPT-140, ADAPT-141)

## 2. Docs
Files: README.md, site/manual.html, CHANGELOG.md

- [x] 2.1 "Which change gates an edit" in the manual (both copies), the git hook's pointer to it, both `Files:` line passages that say the hooks use those lines only between changes of a branch, and the unreleased changelog entries (Changed, and the Fixed one about another change on the default branch) (no-scenario: docs)
