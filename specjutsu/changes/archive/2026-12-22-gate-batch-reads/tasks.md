## 1. Reader
Files: crates/sj-core/src/git.rs, crates/sj-core/tests/git_tree.rs
- [x] 1.1 `Git::tree(rev)`: list once, read every file through one `git cat-file --batch` (GATE-202, GATE-203)

## 2. Gate
Files: crates/sj-core/src/gate.rs, crates/sj-core/src/ids/clash.rs, crates/sj-cli/tests/it/gate_batch_reads.rs, crates/sj-cli/tests/it/main.rs
- [x] 2.1 `prepare`, `base_mapped_tests` and `ids::clash::find` read the base through the reader (GATE-198..201)

## 3. The other loops over files at a commit
Files: crates/sj-core/src/audit.rs, crates/sj-core/src/gate/test_drift.rs, crates/sj-core/src/ids/rebase.rs
- [x] 3.1 The test-drift check's scan of the files at a `test(<ID>)` commit reads through the reader; `list_edits` stays on `git show` (GATE-204)
- [x] 3.2 `audit::run` and `sj ids rebase`'s loops over base files read through the reader; what each does with an unreadable file stays as it is (no-scenario: pure move, covered by the existing AUDIT and IDS tests)

## 4. Docs
Files: CHANGELOG.md
- [x] 4.1 CHANGELOG entry under `### Fixed` (no-scenario: docs)
