# Tasks

## 1. sj verify
Files: crates/sj-core/src/agent_loop/verify.rs, crates/sj-core/src/gate.rs, crates/sj-core/src/git.rs, crates/sj-cli/src/main.rs, crates/sj-cli/tests/it/**
- [x] 1.1 Report unpushed `feat` commits without a red commit, by mode, reading subjects through one function shared with `gate::history`; fix a test fixture only where its history has such a commit (LOOP-233..235)
- [x] 1.2 Print the note on a shallow clone (LOOP-236)

## 2. Prompts and skills
Files: skills/sj-apply/**, skills/sj-finish/**, skills/sj-debug/**, adapters/claude/agents/**, crates/sj-adapters/assets/**, .claude/skills/**, .agents/skills/**, .claude/agents/**, crates/sj-adapters/tests/skills.rs
- [x] 2.1 Say in the implementer and single prompts, their agent files, `sj-debug` and `sj-apply` what a `feat` subject may name (SKILL-158, SKILL-159)
- [ ] 2.2 Run `sj verify` before the merge and before the push in `sj-finish` (SKILL-160, SKILL-092, SKILL-090, SKILL-091)

## 3. Docs
Files: README.md, site/manual.html, CONTRIBUTING.md, CHANGELOG.md
- [x] 3.1 Describe the check, the `no-red-commit` kind and `history_warnings` under `sj verify` in README and the manual; name it where they describe the commit pair, the commit-msg hook, `sj-finish`'s steps and, in the manual, `sj gate --since` and the FAQ on it; search both for phrases describing the old behaviour; add the rule to CONTRIBUTING.md's green step, and a changelog entry that names the new problem line for projects that squash red and green locally (no-scenario: docs)
