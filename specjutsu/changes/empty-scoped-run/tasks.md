# Tasks

## 1. Scenario runs
Files: crates/sj-core/src/run/**, crates/sj-core/src/ledger.rs, crates/sj-cli/src/main.rs, crates/sj-cli/tests/it/**
- [x] 1.1 A suite that ran none of its mapped tests fails the run (RUN-067, RUN-068, RUN-069, RUN-009)
- [x] 1.2 A runner that fails before any test is red (RUN-070, RUN-071, RUN-076)
- [x] 1.3 A Vitest hook that throws is red (RUN-073, RUN-074, RUN-075)
- [x] 1.4 A lost test gets no `no test of` line (RUN-079)

## 2. Verify and docs
Files: crates/sj-core/src/agent_loop/verify.rs, crates/sj-cli/tests/it/**, CHANGELOG.md, README.md, site/**, crates/sj-adapters/assets/skills/sj-apply/**, skills/sj-apply/**, .claude/skills/sj-apply/**, .agents/skills/sj-apply/**
- [ ] 2.1 verify reports not-run (LOOP-252, LOOP-260)
- [ ] 2.2 CHANGELOG, manual, and `not-run` in sj-apply's task-reviewer prompt (no-scenario: docs)
