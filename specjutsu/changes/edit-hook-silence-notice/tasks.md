# Tasks

## 1. Trace
Files: crates/sj-core/src/hook.rs, crates/sj-core/src/**, crates/sj-cli/tests/**
- [x] 1.1 `decide` appends judged source paths to `<git-dir>/specjutsu/edits` (ADAPT-062)
- [x] 1.2 The trace goes to the git directory of the work tree that judged the file (ADAPT-063)
- [x] 1.3 A trace write failure is ignored (ADAPT-064)

## 2. Notices
Files: crates/sj-core/src/agent_loop/**, crates/sj-core/src/**, crates/sj-adapters/src/enforcement.rs, crates/sj-cli/src/main.rs, crates/sj-cli/tests/**
- [ ] 2.1 `sj verify` prints per-file and never-run notices without failing (LOOP-068, LOOP-069)
- [ ] 2.2 `sj status` and `sj next` print one notice line (LOOP-070, LOOP-071)
- [ ] 2.3 No notice without an installed pre-edit hook (LOOP-072)

## 3. Docs
Files: site/manual.html, CHANGELOG.md
- [ ] 3.1 Describe the trace and notice in site/manual.html and CHANGELOG.md (no-scenario: docs)
