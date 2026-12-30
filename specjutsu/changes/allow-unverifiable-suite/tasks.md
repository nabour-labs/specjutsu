# Tasks

## 1. Config
Files: crates/sj-core/src/config.rs, crates/sj-core/tests/**
- [x] 1.1 Parse, check and write back `allow_unverifiable` (CONF-111..114)

## 2. Gate
Files: crates/sj-core/src/gate.rs, crates/sj-core/src/gate/**, crates/sj-core/src/agent_loop/verify.rs, crates/sj-core/tests/**, crates/sj-cli/tests/**
- [x] 2.1 Accepted tests are warnings, per suite (GATE-256..258, GATE-263, GATE-034, GATE-061)
- [x] 2.2 The merge base or a `config` exemption decides (GATE-259..262, GATE-264)
- [x] 2.3 `sj verify` applies the same rule (LOOP-265, LOOP-266)

## 3. Skill
Files: crates/sj-adapters/assets/skills/sj-apply/**, skills/sj-apply/**, .claude/skills/sj-apply/**, .agents/skills/sj-apply/**, crates/sj-adapters/tests/skills.rs
- [ ] 3.1 The test-writing guide names the setting and its exemption (SKILL-029, SKILL-030)

## 4. Docs
Files: README.md, site/**, CHANGELOG.md
- [ ] 4.1 Changelog, and the new setting and output line in README (skipped-suite paragraph, `sj verify` section) and `site/manual.html` (skipped-suite bullet, `unverifiable` and `baseline-added` rows, `--allow-unverifiable`, `sj verify`); review this task on its own (no-scenario: docs)
