# Tasks

<!--
One checkbox line per task, grouped under numbered headings. Each task names the scenario
IDs it covers in parentheses, for example (AUTH-005) or (AUTH-005..007). A task that covers
no scenario says why: (no-scenario: docs). A group may have a `Files:` line of
comma-separated globs directly under its heading; `sj watch` flags edits outside them.

A task that edits a shipped skill under crates/sj-adapters/assets/skills/<skill>/ also lists
skills/<skill>/**, .claude/skills/<skill>/** and .agents/skills/<skill>/** in `Files:`: this
repo checks in its own installed copies, and CI fails when `sj update --dry-run` would change
them. Run `cargo build -p specjutsu` before `sj update` so it sees the new text.
-->

## 1. Fix hint

Files: crates/sj-core/src/agent_loop/**, crates/sj-core/src/gate.rs, crates/sj-cli/tests/it/**

- [x] 1.1 Send a scenario the gate can't prove for a skipped suite to `sj test` (LOOP-060..063, LOOP-270..276)

## 2. Docs

Files: README.md, CHANGELOG.md, site/manual.html

- [ ] 2.1 Describe the hint in the README and manual, say `sj gate` still fails such a scenario as `unverifiable` without `allow_unverifiable`, and add a CHANGELOG entry (no-scenario: docs)

## 3. Skill

Files: crates/sj-adapters/assets/skills/sj-verify/**, skills/sj-verify/**, .claude/skills/sj-verify/**, .agents/skills/sj-verify/**, crates/sj-adapters/assets/skills/sj-apply/**, skills/sj-apply/**, .claude/skills/sj-apply/**, .agents/skills/sj-apply/**

- [ ] 3.1 Have sj-verify follow the `fix:` line of `awaiting-gate` instead of calling it a gate command, and have the sj-apply review prompts say the same (no-scenario: docs)
