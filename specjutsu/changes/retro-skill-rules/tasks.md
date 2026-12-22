# Tasks

## 1. Room and sj-finish
Files: skills/sj-finish/**, skills/sj-propose/**, adapters/claude/agents/**, crates/sj-adapters/assets/**, crates/sj-adapters/src/claude.rs, .claude/skills/**, .agents/skills/**, .claude/agents/**, crates/sj-adapters/tests/skills.rs, crates/sj-cli/tests/it/**
- [ ] 1.1 Move the `sj spec infer` list and the refused-cleanup text to their reference files, ship both through `REFERENCES`, and point to them (SKILL-165, SKILL-021)
- [ ] 1.2 Have what follows the approval reviewed, and name `sj-finish` in the `sj-review` agent's description (SKILL-161, ADAPT-131)

## 2. sj-apply
Files: skills/sj-apply/**, skills/sj-review/**, adapters/claude/agents/**, crates/sj-adapters/assets/**, .claude/skills/**, .agents/skills/**, .claude/agents/**, crates/sj-adapters/tests/skills.rs
- [ ] 2.1 Fix the whole class, and check it in the re-review (SKILL-162, SKILL-163)

## 3. sj-propose
Files: skills/sj-propose/**, crates/sj-adapters/assets/**, .claude/skills/**, .agents/skills/**, crates/sj-adapters/tests/skills.rs
- [ ] 3.1 Read each SHALL clause and each no-scenario task against the specs (SKILL-164)

## 4. Docs
Files: README.md, site/manual.html, CHANGELOG.md
- [ ] 4.1 Describe the three rules where README and the manual describe `sj-finish`, the fix loop, `sj-propose`, what `[review] final` turns on and which skills dispatch `sj-review`; search both for phrases describing the old behaviour; list the two new files in README's table of reference files, and add the changelog entry (no-scenario: docs)
