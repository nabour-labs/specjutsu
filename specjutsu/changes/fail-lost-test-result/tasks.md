# Tasks

## 1. Lost results

Files: crates/sj-runners/**, crates/sj-core/src/**, crates/sj-cli/**

- [ ] 1.1 Fail a Cargo scenario run that loses a selected test's result, print it and record it, in Cargo-only and mixed-runner projects (RUN-063..066, RUN-077, RUN-078, RUN-009)
- [ ] 1.2 Report lost tests in sj verify, with a fix line, and don't reuse a run that has one (LOOP-250, LOOP-251, LOOP-127..129)

## 2. Docs

Files: README.md, CHANGELOG.md, site/**, crates/sj-adapters/assets/skills/sj-apply/**, skills/sj-apply/**, .claude/skills/sj-apply/**, .agents/skills/sj-apply/**

- [ ] 2.1 Describe lost results in the README, the manual, the changelog and the sj-apply task reviewer prompt (no-scenario: docs)
