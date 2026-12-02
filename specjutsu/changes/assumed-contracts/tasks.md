# Tasks

## 1. Parse the marker
Files: crates/sj-core/src/spec.rs, crates/sj-core/src/authoring/**, crates/sj-core/tests/**, crates/sj-cli/tests/**
- [x] 1.1 Accept `[assumed]` and report it in `sj spec show --json` (SPEC-038, SPEC-039, SPEC-075)
- [x] 1.2 Leave `[assumed]` out of scenario fingerprints (GATE-076, GATE-077)
- [x] 1.3 Archive keeps or drops the marker by the change's copy (SPEC-076, SPEC-077)

## 2. Report assumed scenarios
Files: crates/sj-core/src/agent_loop/**, crates/sj-cli/src/**, crates/sj-cli/tests/**
- [x] 2.1 `sj verify` warns about every assumed scenario and still passes (LOOP-055, LOOP-056, LOOP-058)
- [x] 2.2 `sj status` counts assumed scenarios (LOOP-057)

## 3. Skills and docs
Files: crates/sj-adapters/assets/skills/**, crates/sj-adapters/tests/**, skills/**, .claude/skills/**, .agents/skills/**, README.md, site/manual.html, CHANGELOG.md
- [x] 3.1 [P] sj-propose and sj-clarify describe `[assumed]` (SKILL-024, SKILL-025)
- [x] 3.2 [P] Document `[assumed]` in the README and manual (no-scenario: docs)
