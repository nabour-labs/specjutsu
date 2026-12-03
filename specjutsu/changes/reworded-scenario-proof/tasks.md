# Tasks

## 1. Red-on-base for modified scenarios
Files: crates/sj-core/src/gate.rs, crates/sj-core/src/audit.rs, crates/sj-core/tests/**, crates/sj-cli/tests/**
- [x] 1.1 Find untouched tests and accept them beside a red one (GATE-081, GATE-082)
- [x] 1.2 Tests for what must still fail (GATE-083..088)
- [x] 1.3 Copied scenarios of the edited requirement still pass (GATE-007..011)

## 2. The gate's proof
Files: crates/sj-core/src/gate.rs, crates/sj-core/src/ledger.rs, crates/sj-core/src/git.rs, crates/sj-core/src/agent_loop/**, crates/sj-cli/src/main.rs, crates/sj-core/tests/**, crates/sj-cli/tests/**
- [ ] 2.1 Record the scenarios the gate proves (LEDGER-016..019)
- [ ] 2.2 Verify and task done accept the recorded proof (LOOP-060)
- [ ] 2.3 Fix lines in verify and task done (LOOP-061..063)

## 3. Docs
Files: README.md, CHANGELOG.md, site/manual.html, skills/**, .claude/skills/**, .agents/skills/**, crates/sj-adapters/assets/**
- [ ] 3.1 README, manual and changelog: untouched tests, the recorded proof, fix lines (no-scenario: docs)
- [ ] 3.2 sj-propose, sj-apply and sj-verify: when to reword without `[keep]`, and running the gate for late scenarios (no-scenario: docs)
