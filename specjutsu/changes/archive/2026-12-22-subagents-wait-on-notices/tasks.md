# Tasks

## 1. Prompts
Files: skills/sj-apply/**, crates/sj-adapters/assets/skills/sj-apply/**, .claude/skills/sj-apply/**, .agents/skills/sj-apply/**, crates/sj-adapters/tests/skills.rs
- [x] 1.1 Say in `## Rules` of `test-writer-prompt.md`, `implementer-prompt.md` and `single-prompt.md` how to wait and when a run has ended, and open the test-writer's `## Report` with the rule the other two have (SKILL-137, SKILL-146, SKILL-147; unchanged: SKILL-138)

## 2. Controller
Files: skills/sj-apply/**, crates/sj-adapters/assets/skills/sj-apply/**, .claude/skills/sj-apply/**, .agents/skills/sj-apply/**, crates/sj-adapters/src/claude.rs, crates/sj-adapters/tests/skills.rs
- [x] 2.1 Move the rules for tasks with no scenario word for word to `no-scenario-tasks.md`, ship it through `REFERENCES`, and point the existing SKILL-028 test at the file for the rules that moved, dropping no assertion (SKILL-149)
- [x] 2.2 Add the controller's check to the **Subagents.** paragraph of `SKILL.md` (SKILL-148)

## 3. Agent files
Files: adapters/claude/agents/**, crates/sj-adapters/assets/claude/agents/**, .claude/agents/**, crates/sj-cli/tests/it/stage_models.rs
- [x] 3.1 Replace the waiting line of the four agent files `sj-tests.md`, `sj-implement.md`, `sj-single.md` and `sj-review.md` with the new rule (ADAPT-130; unchanged: ADAPT-088)

## 4. Docs
Files: README.md, CHANGELOG.md
- [x] 4.1 Describe the waiting rules and the controller's check in README.md, where the sentence on `sj-implement` and `sj-single` ending their background runs now covers `sj-tests` too, list `no-scenario-tasks.md` in its table of reference files, and add the CHANGELOG entry (no-scenario: docs)
