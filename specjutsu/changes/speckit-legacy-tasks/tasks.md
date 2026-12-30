# Tasks

## 1. Validate
Files: crates/sj-core/src/authoring/**, crates/sj-core/tests/**, crates/sj-cli/tests/**

- [x] 1.1 Skip the task rule for tasks listed in legacy-tasks.txt (SPEC-120)

## 2. Import
Files: crates/sj-core/src/import/**, crates/sj-core/tests/**, crates/sj-cli/tests/**

- [x] 2.1 Write legacy-tasks.txt and refuse a source file in its way (IMP-038, IMP-039); the IMP-003 test's output list gains the file, and the MIG-004 test stops tolerating `task names no scenario`

## 3. Docs
Files: README.md, site/manual.html, CHANGELOG.md

- [x] 3.1 Document the legacy task list in the validate, import and migrate docs (README.md, site/manual.html), searching them for the old rule's phrases, and in the changelog (no-scenario: docs)
