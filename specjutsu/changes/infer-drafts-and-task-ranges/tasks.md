# Tasks

## 1. Readable inferred headings
Files: crates/sj-core/src/authoring/infer.rs, crates/sj-cli/tests/spec_infer.rs, crates/sj-core/tests/**
- [x] 1.1 Drop describe titles unless needed to tell tests apart (SPEC-052, SPEC-086)
- [x] 1.2 Placeholders become words (SPEC-087)

## 2. Drafted scenario bodies
Files: crates/sj-core/src/authoring/infer.rs, crates/sj-cli/tests/spec_infer.rs, crates/sj-core/tests/**
- [ ] 2.1 Draft WHEN/THEN from Rust tests with one review marker (SPEC-053, SPEC-067, SPEC-088)
- [ ] 2.2 Draft THEN from JS/TS expect chains (SPEC-089)
- [ ] 2.3 Draft THEN from pytest asserts and raises (SPEC-090)
- [ ] 2.4 Fall back to markers and cap long THENs (SPEC-091, SPEC-093)
- [ ] 2.5 Proposal without marker text (SPEC-092)
- [ ] 2.6 Read one-line tests from their own line (SPEC-094)

## 3. Several tasks at once
Files: crates/sj-core/src/agent_loop/task.rs, crates/sj-cli/src/main.rs, crates/sj-cli/tests/**
- [x] 3.1 Ranges, lists and all (LOOP-067, LOOP-068)
- [x] 3.2 Refusals in a batch (LOOP-069, LOOP-070, LOOP-071)

## 4. Docs
Files: README.md, crates/sj-adapters/assets/skills/**, .claude/skills/**, .agents/**, docs/**
- [ ] 4.1 README infer and task done sections, sj-propose skill (no-scenario: docs)
