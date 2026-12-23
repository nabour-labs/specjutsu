# Tasks

## 1. A submodule is absent
Files: crates/sj-core/src/git.rs, crates/sj-core/src/gate/test_drift.rs, crates/sj-core/tests/git_tree.rs, crates/sj-cli/tests/it/gate_submodules.rs, crates/sj-cli/tests/it/base_read_errors.rs, crates/sj-cli/tests/it/main.rs
- [x] 1.1 `Git::tree` leaves submodules out, so `Tree::paths()` lists files only (GATE-213; unchanged: GATE-209..212, GATE-215)
- [x] 1.2 The test-drift check's list of edits leaves submodules out of each side of its diff (GATE-214)

## 2. Docs
Files: README.md, site/manual.html, CHANGELOG.md
- [ ] 2.1 Say in the README's gate section and the manual's `sj gate` entry, next to the unreadable base file, that a submodule counts as absent; where both describe the replay of a `test(<ID>)` commit (README's "or the file is a link, a submodule or a binary file", and the same text in the manual), stop saying that a submodule is replayed and say that moving one is no edit; add a CHANGELOG entry under Unreleased `### Fixed` (no-scenario: docs)
