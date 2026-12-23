# Tasks

## 1. The branch's files are read as the base's are
Files: crates/sj-core/src/audit.rs, crates/sj-cli/tests/it/audit_not_utf_8.rs, crates/sj-cli/tests/it/audit_registry.rs, crates/sj-cli/tests/it/base_read_errors.rs, crates/sj-cli/tests/it/main.rs
- [x] 1.1 The audit reads the branch's changed files as bytes and decodes them as the base's are (GATE-216; unchanged: GATE-217)
- [x] 1.2 The `--registry` check takes the branch's manifests from the files the audit has read (GATE-218)

## 2. Docs
Files: README.md, site/manual.html, CHANGELOG.md
- [ ] 2.1 Say in the README's `sj audit` section, and in the manual next to what it says of `sj audit` under `sj gate`'s `--base`, that a file with bytes from another encoding, such as Latin-1, is still compared on both sides; add a CHANGELOG entry under Unreleased `### Fixed` (no-scenario: docs)
