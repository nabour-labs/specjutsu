# Tasks

## 1. Gate hints
Files: crates/sj-core/src/gate.rs, crates/sj-core/src/agent_loop/verify.rs, crates/sj-cli/src/main.rs, crates/sj-core/tests/**, crates/sj-cli/tests/**
- [x] 1.1 Fix hint for unspecified changes in gate and verify (GATE-090, LOOP-073)
- [x] 1.2 Kinds in the unknown-exemption reason and in `sj gate --help` (GATE-091, GATE-092)

## 2. CI output
Files: crates/sj-core/src/ci.rs, crates/sj-core/src/gate.rs, crates/sj-core/src/audit.rs, crates/sj-cli/src/main.rs, scripts/action/**, crates/sj-cli/tests/**, crates/sj-core/tests/**
- [x] 2.1 Fix hints under Other problems in the comment (CI-018)
- [x] 2.2 `--annotations <file>` on gate and audit (CI-015, CI-016)
- [x] 2.3 The action prints the result and annotations to the log (CI-017)

## 3. Docs
Files: README.md, docs/**, site/**, crates/sj-adapters/assets/**, action.yml
- [ ] 3.1 Describe the hint, the kinds, annotations and the action log (no-scenario: docs)
