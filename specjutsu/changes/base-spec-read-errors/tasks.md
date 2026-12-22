# Tasks

## 1. Unreadable is not absent
Files: crates/sj-core/src/git.rs, crates/sj-core/src/audit.rs, crates/sj-core/src/spec.rs, crates/sj-core/src/gate.rs, crates/sj-core/src/ids/clash.rs, crates/sj-core/src/ids/rebase.rs, crates/sj-core/tests/git_tree.rs, crates/sj-cli/tests/it/base_read_errors.rs, crates/sj-cli/tests/it/gate_batch_reads.rs, crates/sj-cli/tests/it/main.rs
- [x] 1.1 A `Tree` reader that returns `None` only for an absent path or a submodule, used for the audit's changed files; its `--registry` check takes the base's manifests from them (GATE-209; unchanged: GATE-211, GATE-212)
- [ ] 1.2 `base_spec_root` reads `specjutsu.toml` through its callers' `Tree` and passes a read error on, in the gate, `sj verify`, the clash check and `sj ids rebase` (GATE-210)

## 2. Docs
Files: README.md, site/manual.html, CHANGELOG.md
- [x] 2.1 Say that a base file git can't read ends the run with exit 2, naming the file: in the README's `sj audit` section (its exit codes), its gate section and its list of what `sj ids rebase` refuses, and in the manual's `sj gate`, `sj verify` and `sj ids rebase` entries; and add a CHANGELOG entry under Unreleased `### Fixed` (no-scenario: docs)
