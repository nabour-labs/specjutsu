# Tasks

## 1. The scans
Files: crates/sj-core/src/testscan/**, crates/sj-core/src/lib.rs, crates/sj-core/src/gate.rs, crates/sj-core/src/audit.rs, crates/sj-core/src/migrate/mod.rs, crates/sj-cli/src/main.rs, crates/sj-core/tests/scan_not_utf_8.rs, crates/sj-cli/tests/it/scan_not_utf_8.rs, crates/sj-cli/tests/it/main.rs, crates/sj-cli/tests/it/base_read_errors.rs
- [x] 1.1 One reader for the working tree's test files, used by `scan_project` and `scan_tree` (TRACE-042..045, RUN-059..061, GATE-219)
- [x] 1.2 The gate's check for untouched tests reads through it (GATE-220)
- [x] 1.3 `sj audit` reads the branch's changed files through it (GATE-225..227)
- [x] 1.4 `sj migrate --write` warns when it can't scan the tests (MIG-028)

## 2. The commands that edit test files
Files: crates/sj-core/src/testscan/**, crates/sj-core/src/authoring/infer.rs, crates/sj-core/src/ids/rebase.rs, crates/sj-cli/tests/it/scan_not_utf_8.rs, crates/sj-cli/tests/it/edit_not_utf_8.rs, crates/sj-cli/tests/it/main.rs
- [x] 2.1 `sj spec infer` and `sj ids rebase` read through it and write the file's own bytes back (SPEC-118, SPEC-119, IDS-063)

## 3. Docs
Files: README.md, site/manual.html, CHANGELOG.md
- [x] 3.1 Say in the README's trace section and the manual's `sj trace` entry that a test file with other bytes, such as Latin-1, is read like any other, that a 16-bit encoding isn't, and that an unreadable test file stops the command with exit 2; say the last in the README's audit section and the manual's `sj audit` entry too, and `sj migrate`'s warning where its `next:` line is described; correct any text that says otherwise; CHANGELOG entries under Unreleased `### Fixed` (no-scenario: docs)

## 4. The commands that hid the scan's error
Files: crates/sj-core/src/agent_loop/task.rs, crates/sj-core/src/agent_loop/mod.rs, crates/sj-core/src/hook.rs, crates/sj-cli/tests/it/scan_not_utf_8.rs, README.md, site/manual.html, CHANGELOG.md
- [ ] 4.1 `sj task done` stops at a test file it can't read, and the pre-edit hook names it (LOOP-237, ADAPT-132)
