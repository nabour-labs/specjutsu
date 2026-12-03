# Tasks

## 1. Record and report test times
Files: crates/sj-runners/**, crates/sj-core/src/ledger.rs, crates/sj-core/src/run/**, crates/sj-core/src/config.rs, crates/sj-core/src/adopt.rs, crates/sj-cli/src/**, crates/sj-core/tests/**, crates/sj-cli/tests/**, crates/sj-runners/tests/**
- [x] 1.1 Parse the JUnit time and keep it in the ledger (LEDGER-016, LEDGER-017)
- [x] 1.2 The `[test] slow_after` setting (CONF-043)
- [x] 1.3 `sj test` lists slow tests and gives `ms` in JSON (RUN-005..007, RUN-020, RUN-021)

## 2. Warn in verify
Files: crates/sj-core/src/agent_loop/**, crates/sj-cli/src/**, crates/sj-cli/tests/**
- [x] 2.1 `sj verify` warns about slow scenarios (LOOP-060, LOOP-061)
- [x] 2.2 A test that no longer runs for a scenario never warns (LOOP-062)

## 3. Skills and docs
Files: crates/sj-adapters/assets/skills/sj-apply/**, crates/sj-adapters/tests/**, skills/sj-apply/**, .claude/skills/sj-apply/**, .agents/skills/sj-apply/**, README.md, site/manual.html, CHANGELOG.md
- [x] 3.1 [P] writing-good-tests.md says to keep tests fast (SKILL-031)
- [x] 3.2 [P] Document `slow_after`, the `slow` lines and the Cargo gap in the README and manual; CHANGELOG entry (no-scenario: docs)
