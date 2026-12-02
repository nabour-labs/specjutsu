# Tasks

## 1. Archive
Files: crates/sj-core/src/authoring/archive.rs, crates/sj-core/src/authoring/blocks.rs, crates/sj-core/tests/**, crates/sj-cli/tests/**
- [x] 1.1 Match MODIFIED scenarios by ID, else by name (SPEC-078, SPEC-079)
- [ ] 1.2 Write ADDED and MODIFIED scenarios without the keep marker (SPEC-043, SPEC-080)

## 2. Gate
Files: crates/sj-core/src/gate.rs, crates/sj-core/src/spec.rs, crates/sj-core/tests/**, crates/sj-cli/tests/**
- [ ] 2.1 Dropping the keep marker is unchanged (GATE-078)
- [ ] 2.2 Read the keep marker from changes archived on the branch (GATE-079, GATE-080)

## 3. Dry run
Files: crates/sj-core/src/authoring/*.rs, crates/sj-core/src/agent_loop/verify.rs, crates/sj-core/tests/**, crates/sj-cli/tests/**
- [ ] 3.1 Validate reports what archive would refuse (SPEC-081, SPEC-047)
- [ ] 3.2 Verify reports what archive would refuse (LOOP-059)
- [ ] 3.3 Copied scenarios of the edited requirements still pass (SPEC-044..046, SPEC-076, SPEC-077, GATE-076, GATE-077)

## 4. Docs
Files: README.md, CHANGELOG.md, site/manual.html, skills/**, .claude/skills/**, .agents/skills/**, crates/sj-adapters/assets/**
- [ ] 4.1 README, manual and changelog: archive matching, keep markers, the new errors (no-scenario: docs)
- [ ] 4.2 sj-propose: keep every scenario ID; sj-finish: what archive does to keep (no-scenario: docs)
