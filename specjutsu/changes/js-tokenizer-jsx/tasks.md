# Tasks

## 1. Tokenizer
Files: crates/sj-core/src/testscan/js.rs, crates/sj-core/tests/scan_js.rs, CHANGELOG.md
- [x] 1.1 JSX closing tags and characters with no closer (TRACE-050, TRACE-052, TRACE-053), with `quoted()`'s comment
- [x] 1.2 Regex after a condition or a block (TRACE-051)
- [x] 1.3 CHANGELOG entry (no-scenario: docs)

## 2. Function extents
Files: crates/sj-core/src/testscan/js.rs, crates/sj-core/src/audit.rs, crates/sj-core/tests/scan_js.rs, CHANGELOG.md
- [ ] 2.1 JSX-bodied helpers end at their last tag, with the CHANGELOG entry (AUDIT-083)
