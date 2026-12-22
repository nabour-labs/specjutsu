# Tasks

## 1. Review before approval
Files: skills/sj-clarify/**, skills/sj-propose/**, skills/sj-review/**, crates/sj-adapters/assets/skills/sj-clarify/**, crates/sj-adapters/assets/skills/sj-propose/**, crates/sj-adapters/assets/skills/sj-review/**, .claude/skills/sj-clarify/**, .claude/skills/sj-propose/**, .claude/skills/sj-review/**, .agents/skills/sj-clarify/**, .agents/skills/sj-propose/**, .agents/skills/sj-review/**, crates/sj-adapters/tests/skills.rs
- [x] 1.1 Add the plan review step to `sj-clarify`, before the approval step, with its record (SKILL-150, SKILL-151, SKILL-152, SKILL-153; unchanged: SKILL-102)
- [x] 1.2 Point `sj-propose`'s check step at it, before the approval (SKILL-154; unchanged: SKILL-101)
- [ ] 1.3 Name the callers in `sj-review`'s plan mode (SKILL-157; unchanged: SKILL-036)

## 2. No repeat in sj-apply
Files: skills/sj-apply/**, crates/sj-adapters/assets/skills/sj-apply/**, .claude/skills/sj-apply/**, .agents/skills/sj-apply/**, crates/sj-adapters/tests/skills.rs
- [ ] 2.1 Have the plan review section of `sj-apply` check the record first (SKILL-155; unchanged: SKILL-035)

## 3. Batch
Files: skills/sj-orchestrate/**, crates/sj-adapters/assets/skills/sj-orchestrate/**, .claude/skills/sj-orchestrate/**, crates/sj-adapters/tests/skills.rs
- [ ] 3.1 Put the plan review in step 3 of the feature brief's chain and in its fix path (SKILL-156; unchanged: SKILL-124)

## 4. Agent file
Files: crates/sj-adapters/src/claude.rs, .claude/agents/**, crates/sj-cli/tests/it/stage_models.rs
- [ ] 4.1 Name the three dispatching skills in the `sj-review` agent's description (ADAPT-131)

## 5. Docs
Files: README.md, site/**, CHANGELOG.md
- [ ] 5.1 Correct every place in README.md and site/ that puts the plan review in `sj-apply` or after the approval, or says only `sj-apply` dispatches `sj-review`, and add the changelog entries (no-scenario: docs)
